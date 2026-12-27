//! Web requests, only ever made if the user said yes to going online.

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Uses the curl that ships with Windows 10/11, so no HTTP library is needed.
/// `None` if it fails for any reason.
pub fn get(args: &[&str], url: &str) -> Option<Vec<u8>> {
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32/curl.exe");
    let mut curl = Command::new(if system.is_file() { system } else { "curl".into() });
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        curl.creation_flags(CREATE_NO_WINDOW);
    }
    let out = curl
        .args(["--silent", "--fail", "--proto", "=https", "--user-agent", "Deadline"])
        .args(args)
        .arg(url)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}
