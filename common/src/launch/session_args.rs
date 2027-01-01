use super::*;

/// Starts `exe` with `args` as the signed-in session user and waits up to `timeout` for it to finish.
pub fn session_user_args_wait(exe: &Path, args: &[&str], timeout: std::time::Duration) -> bool {
    use std::process::Stdio;
    let ms = timeout.as_millis().min(u32::MAX as u128) as u32;
    if elevated() {
        return as_session_user_wait(&args_cmdline(exe, args), exe_dir(exe).as_deref(), Some(ms));
    }
    let mut c = Command::new(exe);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(d) = exe_dir(exe) {
        c.current_dir(d);
    }
    let Ok(mut child) = c.spawn() else { return false };
    let deadline = std::time::Instant::now() + timeout;
    loop {
        if child.try_wait().ok().flatten().is_some() || std::time::Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    true
}
