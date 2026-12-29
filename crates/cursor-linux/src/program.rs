//! The programs of the desktop: found in `PATH`, run without a shell and not waited for forever.

use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use cursor_core::Result;

use crate::{Surroundings, refused};

pub fn find(around: &Surroundings, name: &str) -> Option<PathBuf> {
    std::env::split_paths(&around.path)
        // A relative folder would run whatever is where the program was started.
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(name))
        .find(|p| {
            p.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
}

/// What the program says, without its last line break.
pub fn run(
    around: &Surroundings,
    name: &str,
    args: &[&str],
    variables: &[(&str, &str)],
) -> Result<String> {
    let path = find(around, name).ok_or_else(|| refused(format!("{name} is not installed")))?;
    let failed = |why: String| refused(format!("{name} {why}"));
    let mut command = Command::new(path);
    command
        .args(args)
        .env("HOME", &around.home)
        .env("XDG_CONFIG_HOME", around.config())
        .envs(variables.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let deadline = Instant::now() + around.patience;
    let mut child = command
        .spawn()
        .map_err(|e| failed(format!("did not start: {e}")))?;
    let (send, said) = mpsc::channel();
    if let Some(mut out) = child.stdout.take() {
        std::thread::spawn(move || {
            let mut text = String::new();
            let read = out.read_to_string(&mut text).map(|_| text);
            // Nobody listens when it took too long.
            let _ = send.send(read);
        });
    }
    let text = said.recv_timeout(around.patience);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            _ => break None,
        }
    };
    let (Ok(text), Some(status)) = (text, status) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(failed("did not answer in time".into()));
    };
    if !status.success() {
        return Err(failed(format!("failed ({status})")));
    }
    let mut text = text.map_err(|e| failed(format!("said something that is not text: {e}")))?;
    if text.ends_with('\n') {
        text.pop();
    }
    Ok(text)
}
