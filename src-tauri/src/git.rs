use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitInfo {
    pub branch: Option<String>,
    pub dirty: bool,
}

/// Best-effort read of the current branch and working tree state.
///
/// Missing git or a non-repository folder simply yields empty info.
pub fn git_info(root: &Path) -> GitInfo {
    let branch = git_output(root, &["rev-parse", "--abbrev-ref", "HEAD"])
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());
    let dirty = git_output(root, &["status", "--porcelain"])
        .map(|text| !text.trim().is_empty())
        .unwrap_or(false);
    GitInfo { branch, dirty }
}

fn git_output(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}
