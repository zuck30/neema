use std::collections::HashMap;

/// Known terminal coding agents: executable token and display label.
///
/// Matching is on the basename of one of the first few arguments, so wrappers
/// like `node /path/to/opencode` and `npx opencode` are recognised too.
pub const KNOWN_AGENTS: &[(&str, &str)] = &[
    ("opencode", "opencode"),
    ("mimocode", "mimocode"),
    ("claude", "claude code"),
    ("codex", "codex"),
    ("gemini", "gemini"),
    ("aider", "aider"),
    ("cursor-agent", "cursor agent"),
    ("amp", "amp"),
    ("goose", "goose"),
    ("cline", "cline"),
    ("crush", "crush"),
    ("qwen", "qwen"),
    ("copilot", "copilot"),
    ("droid", "droid"),
    ("kilo", "kilo"),
    ("kimi", "kimi"),
];

/// Programs that launch another command, so the agent may be in a later
/// argument rather than the executable itself.
const WRAPPERS: &[&str] = &[
    "node", "bun", "deno", "npx", "bunx", "pnpm", "npm", "yarn", "python", "python3", "uv", "uvx",
    "env", "sudo", "exec", "sh", "bash", "zsh", "fish",
];

/// Shells are never shown as the running agent.
const SHELLS: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "fish",
    "dash",
    "ksh",
    "tcsh",
    "csh",
    "nu",
    "elvish",
    "pwsh",
    "powershell",
];

/// Script names that say nothing about the program, so the folder is used.
const GENERIC_SCRIPTS: &[&str] = &["index", "main", "cli", "bin", "run", "start"];

struct ProcessInfo {
    ppid: u32,
    pgid: u32,
    args: String,
}

/// Read one snapshot of the process table: pid, parent, group and command line.
fn process_table() -> Option<HashMap<u32, ProcessInfo>> {
    let output = std::process::Command::new("ps")
        .args(["-axo", "pid=,ppid=,pgid=,args="])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut table = HashMap::new();
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let Some(pid) = fields.next().and_then(|pid| pid.parse::<u32>().ok()) else {
            continue;
        };
        let Some(ppid) = fields.next().and_then(|ppid| ppid.parse::<u32>().ok()) else {
            continue;
        };
        let Some(pgid) = fields.next().and_then(|pgid| pgid.parse::<u32>().ok()) else {
            continue;
        };
        let args = fields.collect::<Vec<_>>().join(" ");
        if args.is_empty() {
            continue;
        }
        table.insert(pid, ProcessInfo { ppid, pgid, args });
    }
    Some(table)
}

fn token_name(argument: &str) -> String {
    argument
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(argument)
        .trim_end_matches(".exe")
        .trim_end_matches(".mjs")
        .trim_end_matches(".cjs")
        .trim_end_matches(".js")
        .to_lowercase()
}

fn agent_for_token(token: &str) -> Option<&'static str> {
    KNOWN_AGENTS
        .iter()
        .find(|(needle, _)| token == *needle)
        .map(|(_, display)| *display)
}

/// Display name of the first known agent in a command line, if any.
pub fn agent_in_command(command: &str) -> Option<&'static str> {
    let arguments: Vec<&str> = command
        .split_whitespace()
        .filter(|argument| !argument.starts_with('-'))
        .collect();
    let executable = token_name(arguments.first()?);
    if let Some(display) = agent_for_token(&executable) {
        return Some(display);
    }
    if !WRAPPERS.contains(&executable.as_str()) {
        return None;
    }
    arguments
        .iter()
        .skip(1)
        .take(3)
        .find_map(|argument| agent_for_token(&token_name(argument)))
}

/// Short label for whatever program owns the terminal, agent or not.
fn program_name(command: &str) -> Option<String> {
    let arguments: Vec<&str> = command
        .split_whitespace()
        .filter(|argument| !argument.starts_with('-'))
        .collect();
    let executable = token_name(arguments.first()?);
    if SHELLS.contains(&executable.as_str()) {
        return None;
    }
    if let Some(display) = agent_for_token(&executable) {
        return Some(display.to_owned());
    }
    if WRAPPERS.contains(&executable.as_str()) {
        if let Some(script) = arguments.get(1) {
            let mut name = token_name(script);
            if GENERIC_SCRIPTS.contains(&name.as_str()) {
                let parent = script
                    .rsplit_once('/')
                    .map(|(parent, _)| parent)
                    .unwrap_or("");
                let parent = token_name(parent);
                if !parent.is_empty() {
                    name = parent;
                }
            }
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    Some(executable)
}

/// Name of the CLI shown in the terminal header.
///
/// `foreground_pid` comes from `tcgetpgrp` on the pty, so the detected program
/// is whatever the user is actually running, whether it is a known agent, a
/// new one, or an interpreter script.
pub fn detect_agent(shell_pid: u32, foreground_pid: Option<u32>) -> Option<String> {
    let table = process_table()?;
    match foreground_pid {
        Some(foreground) if foreground != shell_pid => {
            let mut candidates: Vec<&str> = Vec::new();
            if let Some(leader) = table.get(&foreground) {
                candidates.push(&leader.args);
            }
            candidates.extend(
                table
                    .iter()
                    .filter(|(pid, info)| **pid != foreground && info.pgid == foreground)
                    .map(|(_, info)| info.args.as_str()),
            );
            for args in &candidates {
                if let Some(name) = agent_in_command(args) {
                    return Some(name.to_owned());
                }
            }
            candidates.iter().find_map(|args| program_name(args))
        }
        Some(_) => None,
        None => deepest_agent(shell_pid, &table),
    }
}

/// Fallback for platforms without a foreground process group: walk the shell
/// descendants and return the deepest known agent.
fn deepest_agent(shell_pid: u32, table: &HashMap<u32, ProcessInfo>) -> Option<String> {
    let mut children: HashMap<u32, Vec<(u32, &str)>> = HashMap::new();
    for (pid, info) in table {
        children
            .entry(info.ppid)
            .or_default()
            .push((*pid, info.args.as_str()));
    }
    let mut best: Option<(usize, &'static str)> = None;
    if let Some(shell) = table.get(&shell_pid) {
        if let Some(name) = agent_in_command(&shell.args) {
            best = Some((0, name));
        }
    }
    let mut frontier: Vec<(u32, usize)> = vec![(shell_pid, 0)];
    while let Some((pid, depth)) = frontier.pop() {
        if depth > 64 {
            continue;
        }
        let Some(entries) = children.get(&pid) else {
            continue;
        };
        for (child, args) in entries {
            let child_depth = depth + 1;
            if let Some(name) = agent_in_command(args) {
                if best.is_none_or(|(best_depth, _)| child_depth >= best_depth) {
                    best = Some((child_depth, name));
                }
            }
            frontier.push((*child, child_depth));
        }
    }
    best.map(|(_, name)| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_agents_behind_interpreters_and_flags() {
        assert_eq!(agent_in_command("opencode"), Some("opencode"));
        assert_eq!(
            agent_in_command("/Users/me/.opencode/bin/opencode --model x"),
            Some("opencode")
        );
        assert_eq!(
            agent_in_command("node /usr/local/lib/node_modules/mimocode/bin/mimocode.js"),
            Some("mimocode")
        );
        assert_eq!(agent_in_command("npx -y claude"), Some("claude code"));
        assert_eq!(agent_in_command("/bin/zsh -l"), None);
        assert_eq!(agent_in_command("git commit -m hello"), None);
        assert_eq!(agent_in_command("vim notes.txt"), None);
    }

    #[test]
    fn finds_the_deepest_agent_in_a_process_tree() {
        // The table comes from the live ps output, so only assert the pure
        // matcher here; detect_agent itself is exercised by the app.
        assert_eq!(
            agent_in_command("bun /opt/homebrew/bin/codex"),
            Some("codex")
        );
    }

    #[test]
    fn labels_foreground_programs_generically() {
        assert_eq!(program_name("kimi").as_deref(), Some("kimi"));
        assert_eq!(program_name("vim notes.txt").as_deref(), Some("vim"));
        assert_eq!(
            program_name("node /Users/me/.kimi-code/bin/kimi.js").as_deref(),
            Some("kimi")
        );
        assert_eq!(
            program_name("node /opt/agent/index.js").as_deref(),
            Some("agent")
        );
        assert_eq!(program_name("/bin/zsh -l"), None);
    }

    #[cfg(unix)]
    #[test]
    fn detects_an_agent_running_under_a_shell() {
        use std::time::Duration;

        let unique = format!(
            "neema-agent-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        );
        let dir = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let script = dir.join("opencode");
        std::fs::write(&script, "#!/bin/sh\nsleep 10\n").expect("write script");
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
                .expect("make script executable");
        }
        let mut child = std::process::Command::new("sh")
            .arg("-c")
            .arg(script.display().to_string())
            .spawn()
            .expect("spawn fake agent");

        let mut detected = None;
        for _ in 0..20 {
            detected = detect_agent(child.id(), None);
            if detected.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = child.kill();
        let _ = child.wait();
        std::fs::remove_dir_all(dir).ok();
        assert_eq!(detected.as_deref(), Some("opencode"));
    }
}
