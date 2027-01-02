//! Only the first Smooth installation waits for the rest of the batch. An update
//! or a mode switch must replace a running bar immediately.
use super::*;

pub(crate) fn install_plugin(i: usize) -> Result<String, String> {
    let mut startup = ShellStartup::default();
    let result = install_step(i, &mut startup);
    startup.finish();
    result
}

#[derive(Default)]
pub(crate) struct ShellStartup {
    // Some means setup succeeded. The bool records whether the logon task exists.
    smooth: Option<bool>,
    overlay: Option<bool>,
}

impl ShellStartup {
    pub(super) fn install(&mut self, name: &str, installed: bool, normal: fn() -> Result<(), String>) -> Result<(), String> {
        match shell_step(name, installed, self.smooth.is_some(), use_smooth) {
            ShellStep::Bar => self.smooth = Some(prepare_smooth(true)?),
            // rs-shell starts the active bar itself. Keep Windows Explorer in charge
            // until both the replacement desktop and the rest of the batch are ready.
            ShellStep::Desktop => {
                self.overlay = rx_setup()?;
                if self.overlay.is_some() {
                    sync_smooth_explorer_pin(false);
                }
            }
            ShellStep::Immediate => normal()?,
        }
        Ok(())
    }

    pub(crate) fn finish(self) {
        if let Some(task) = self.smooth {
            start_smooth(task);
        }
        if let Some(task) = self.overlay {
            start_overlay(task);
        }
    }
}

pub(super) fn start_overlay(task: bool) {
    if task && crate::task::run("rs-overlay").is_ok() { return; }
    // Direct Winlogon registration removes rs-overlay. A regular --overlay would
    // exit on seeing that registration, leaving this session without a desktop.
    if !winrust_common::launch::session_user_args(&rx_dir().join("rs-shell.exe"), &["--after-install"]) {
        log("rs-shell: could not start desktop in the interactive session");
        WARN.lock().unwrap().push(tr!("installer.overlay_is_not_running_now_it_starts_at").into());
    }
}
