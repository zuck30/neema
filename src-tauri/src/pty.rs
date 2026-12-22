use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use portable_pty::{native_pty_system, ChildKiller, CommandBuilder, MasterPty, PtySize};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

const READ_CHUNK_BYTES: usize = 64 * 1024;
/// Batch pty output for at most this long before sending one IPC event.
const OUTPUT_BATCH_WINDOW: Duration = Duration::from_millis(8);
/// Do not let one batch grow past this even under heavy output.
const OUTPUT_BATCH_MAX_BYTES: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionId(pub u64);

impl SessionId {
    pub fn get(self) -> u64 {
        self.0
    }
}

pub type OutputCallback = Arc<dyn Fn(SessionId, String) + Send + Sync>;
pub type ExitCallback = Arc<dyn Fn(SessionId, Option<i32>) + Send + Sync>;

/// Resolve the user's login shell, falling back to `/bin/zsh` as specified.
pub fn shell_path() -> PathBuf {
    if let Some(shell) = std::env::var_os("SHELL") {
        let path = PathBuf::from(&shell);
        if !shell.is_empty() && path.is_file() {
            return path;
        }
    }
    let zsh = PathBuf::from("/bin/zsh");
    if zsh.is_file() {
        return zsh;
    }
    PathBuf::from("/bin/sh")
}

/// Short shell name for the composer status hint.
pub fn shell_name() -> String {
    shell_path()
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("shell")
        .to_owned()
}

enum PtyMessage {
    Data(Vec<u8>),
    Exit(Option<i32>),
}

struct PtyThreads {
    emitter: JoinHandle<()>,
    waiter: JoinHandle<()>,
}

/// One live shell attached to a real pty.
///
/// `id` is stable for the life of the session so stale events from a previous
/// folder or shell can be ignored by the frontend.
pub struct PtySession {
    id: SessionId,
    pid: Option<u32>,
    master: Mutex<Box<dyn MasterPty + Send>>,
    writer: Mutex<Box<dyn Write + Send>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    threads: Mutex<Option<PtyThreads>>,
    exited: Arc<AtomicBool>,
    shutdown_started: AtomicBool,
}

impl PtySession {
    /// Spawn the login shell in `cwd` and start the reader, waiter, and batcher threads.
    pub fn spawn(
        id: SessionId,
        cwd: &Path,
        cols: u16,
        rows: u16,
        on_output: OutputCallback,
        on_exit: ExitCallback,
    ) -> Result<Arc<Self>, AppError> {
        let pty_system = native_pty_system();
        let size = PtySize {
            rows: rows.max(1),
            cols: cols.max(1),
            pixel_width: 0,
            pixel_height: 0,
        };
        let pair = pty_system.openpty(size).map_err(|error| {
            tracing::error!(%error, "could not open pty");
            AppError::ShellFailed
        })?;

        let shell = shell_path();
        let mut command = CommandBuilder::new(&shell);
        // Login shell so aliases, PATH, and the opencode cli behave like a normal terminal.
        command.arg("-l");
        command.cwd(cwd);
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");
        command.env("NEEMA_SESSION", id.get().to_string());

        let mut child = pair.slave.spawn_command(command).map_err(|error| {
            tracing::error!(%error, shell = %shell.display(), "could not spawn shell");
            AppError::ShellFailed
        })?;
        drop(pair.slave);
        let shell_pid = child.process_id();

        let killer = child.clone_killer();
        let reader = pair.master.try_clone_reader().map_err(|error| {
            tracing::warn!(%error, "could not clone pty reader");
            AppError::ShellFailed
        })?;
        let writer = pair.master.take_writer().map_err(|error| {
            tracing::warn!(%error, "could not take pty writer");
            AppError::ShellFailed
        })?;

        let (tx, rx) = mpsc::channel::<PtyMessage>();
        let exited = Arc::new(AtomicBool::new(false));

        let reader_tx = tx.clone();
        let reader_handle = thread::Builder::new()
            .name("neema-pty-read".into())
            .spawn(move || read_loop(reader, reader_tx))
            .map_err(|error| AppError::from_io(error, "spawn pty reader thread"))?;

        let waiter_tx = tx.clone();
        let waiter_exited = Arc::clone(&exited);
        let waiter_handle = thread::Builder::new()
            .name("neema-pty-wait".into())
            .spawn(move || {
                let code = wait_for_child(&mut child);
                let _ = reader_handle.join();
                waiter_exited.store(true, Ordering::SeqCst);
                let _ = waiter_tx.send(PtyMessage::Exit(code));
            })
            .map_err(|error| AppError::from_io(error, "spawn pty waiter thread"))?;

        let emitter_handle = thread::Builder::new()
            .name("neema-pty-emit".into())
            .spawn(move || emit_loop(rx, id, on_output, on_exit))
            .map_err(|error| AppError::from_io(error, "spawn pty emitter thread"))?;

        Ok(Arc::new(Self {
            id,
            pid: shell_pid,
            master: Mutex::new(pair.master),
            writer: Mutex::new(writer),
            killer: Mutex::new(killer),
            threads: Mutex::new(Some(PtyThreads {
                emitter: emitter_handle,
                waiter: waiter_handle,
            })),
            exited,
            shutdown_started: AtomicBool::new(false),
        }))
    }

    pub fn id(&self) -> SessionId {
        self.id
    }

    pub fn is_exited(&self) -> bool {
        self.exited.load(Ordering::SeqCst)
    }

    /// Process id of the login shell, used to find the running CLI agent.
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// Process group currently in the foreground of the pty, if any.
    #[cfg(unix)]
    pub fn foreground_pid(&self) -> Option<u32> {
        let master = self.master.lock().ok()?;
        master
            .process_group_leader()
            .and_then(|pid| u32::try_from(pid).ok())
    }

    #[cfg(not(unix))]
    pub fn foreground_pid(&self) -> Option<u32> {
        None
    }

    /// Forward raw bytes to the pty and flush immediately.
    pub fn write_bytes(&self, bytes: &[u8]) -> Result<(), AppError> {
        let mut writer = self.writer.lock().map_err(|_| AppError::Internal)?;
        writer.write_all(bytes).map_err(|error| {
            tracing::warn!(%error, "pty write failed");
            AppError::NoSession
        })?;
        writer.flush().map_err(|error| {
            tracing::warn!(%error, "pty flush failed");
            AppError::NoSession
        })
    }

    /// Resize the pty so the kernel sends SIGWINCH to the foreground process.
    pub fn resize(&self, cols: u16, rows: u16) -> Result<(), AppError> {
        let master = self.master.lock().map_err(|_| AppError::Internal)?;
        master
            .resize(PtySize {
                rows: rows.max(1),
                cols: cols.max(1),
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|error| {
                tracing::warn!(%error, "pty resize failed");
                AppError::Internal
            })
    }

    pub fn kill(&self) {
        if let Ok(mut killer) = self.killer.lock() {
            if let Err(error) = killer.kill() {
                tracing::debug!(%error, "pty kill returned an error");
            }
        }
    }

    /// Kill the child, wait for its threads to finish, and release handles.
    pub fn shutdown(&self) {
        if self.shutdown_started.swap(true, Ordering::SeqCst) {
            return;
        }
        self.kill();
        let threads = self
            .threads
            .lock()
            .ok()
            .and_then(|mut threads| threads.take());
        if let Some(threads) = threads {
            let _ = threads.emitter.join();
            let _ = threads.waiter.join();
        }
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        self.kill();
    }
}

fn read_loop(mut reader: Box<dyn Read + Send>, tx: mpsc::Sender<PtyMessage>) {
    let mut buffer = vec![0_u8; READ_CHUNK_BYTES];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                if tx.send(PtyMessage::Data(buffer[..count].to_vec())).is_err() {
                    break;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => {
                tracing::debug!(%error, "pty reader stopped");
                break;
            }
        }
    }
}

fn wait_for_child(child: &mut Box<dyn portable_pty::Child + Send + Sync>) -> Option<i32> {
    match child.wait() {
        Ok(status) => {
            if status.success() {
                Some(0)
            } else {
                i32::try_from(status.exit_code()).ok().or(Some(1))
            }
        }
        Err(error) => {
            tracing::warn!(%error, "pty child wait failed");
            None
        }
    }
}

fn emit_loop(
    rx: mpsc::Receiver<PtyMessage>,
    id: SessionId,
    on_output: OutputCallback,
    on_exit: ExitCallback,
) {
    let mut pending: Vec<u8> = Vec::new();
    loop {
        match rx.recv() {
            Ok(PtyMessage::Data(chunk)) => {
                pending.extend_from_slice(&chunk);
                let deadline = Instant::now() + OUTPUT_BATCH_WINDOW;
                loop {
                    if pending.len() >= OUTPUT_BATCH_MAX_BYTES {
                        break;
                    }
                    let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                        break;
                    };
                    match rx.recv_timeout(remaining) {
                        Ok(PtyMessage::Data(more)) => pending.extend_from_slice(&more),
                        Ok(PtyMessage::Exit(code)) => {
                            flush_output(&mut pending, id, &on_output);
                            on_exit(id, code);
                            return;
                        }
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => {
                            flush_output(&mut pending, id, &on_output);
                            return;
                        }
                    }
                }
                flush_output(&mut pending, id, &on_output);
            }
            Ok(PtyMessage::Exit(code)) => {
                flush_output(&mut pending, id, &on_output);
                on_exit(id, code);
                return;
            }
            Err(_) => {
                flush_output(&mut pending, id, &on_output);
                return;
            }
        }
    }
}

fn flush_output(pending: &mut Vec<u8>, id: SessionId, on_output: &OutputCallback) {
    if pending.is_empty() {
        return;
    }
    let encoded = STANDARD.encode(&pending);
    pending.clear();
    on_output(id, encoded);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{channel, Receiver};
    use std::time::Duration;

    fn collect_until(rx: &Receiver<String>, needle: &str, timeout: Duration) -> String {
        let deadline = Instant::now() + timeout;
        let mut collected = String::new();
        while Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(encoded) => {
                    let bytes = STANDARD.decode(encoded).expect("valid base64");
                    collected.push_str(&String::from_utf8_lossy(&bytes));
                    if collected.contains(needle) {
                        return collected;
                    }
                }
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        collected
    }

    #[test]
    fn pty_round_trip_resize_and_clean_exit() {
        let (out_tx, out_rx) = channel::<String>();
        let (exit_tx, exit_rx) = channel::<Option<i32>>();
        let output: OutputCallback = Arc::new(move |_, data| {
            let _ = out_tx.send(data);
        });
        let exit: ExitCallback = Arc::new(move |_, code| {
            let _ = exit_tx.send(code);
        });

        let cwd = std::env::temp_dir();
        let session =
            PtySession::spawn(SessionId(7), &cwd, 80, 24, output, exit).expect("pty should spawn");
        // Use an octal escape so the echoed command line does not contain the
        // marker; collect_until then waits for the command's real output.
        session
            .write_bytes(b"printf 'NEEMA_PTY\\137OK\\n'\r")
            .expect("write command");

        let output_text = collect_until(&out_rx, "NEEMA_PTY_OK", Duration::from_secs(10));
        assert!(
            output_text.contains("NEEMA_PTY_OK"),
            "expected echoed marker, got: {output_text:?}"
        );

        session.resize(120, 40).expect("resize should succeed");
        session.write_bytes(b"exit\r").expect("write exit");

        let code = exit_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("child should exit");
        assert_eq!(code, Some(0));
        session.shutdown();
        assert!(session.is_exited());
    }

    #[test]
    fn shell_name_is_never_empty() {
        assert!(!shell_name().is_empty());
    }
}
