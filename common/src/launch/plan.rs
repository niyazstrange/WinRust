use super::*;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ProgramAction {
    /// Elevated launch through the session token: a non-elevated donor whenever one exists, an elevated donor only when
    /// every donor is elevated (the desktop itself runs elevated), then `runas /trustlevel:0x20000` (never
    /// `ShellExecuteW`).
    SessionToken { cmdline: String, cwd: Option<std::path::PathBuf> },
    /// Elevated fallback for non-program targets: hand off to `explorer.exe` via `executable_args`.
    Explorer { exe: String, target: String },
    /// Unelevated executable: `CreateProcessW` first, then `ShellExecuteW` for apps that ask UAC.
    CreateProcessOrShell { cmdline: String, target: String, cwd: Option<std::path::PathBuf> },
    /// Unelevated `ShellExecuteW("open", file, args)` (empty `args` for a direct open).
    ShellExecute { file: String, args: String },
    /// UIAccess exe: only the shell can start it; see [`uiaccess::shell_start_exe`].
    UiAccess { exe: String },
}

pub(super) fn plan_program(target: &str, is_elevated: bool) -> Option<ProgramAction> {
    let target = target.trim().trim_matches('"').trim();
    if target.is_empty() {
        return None;
    }
    let ext = ext_of(target);
    if ext == "cpl" {
        // keep the applet path as the argument: `control.exe "C:\\Windows\\System32\\appwiz.cpl"` works for a full path too
        let cpl = cpl_target(target);
        let control = system_program("control.exe");
        return Some(if is_elevated {
            ProgramAction::SessionToken { cmdline: args_cmdline(Path::new(&control), &[&cpl]), cwd: None }
        } else {
            ProgramAction::ShellExecute { file: control, args: cpl }
        });
    }
    if matches!(ext.as_str(), "exe" | "com" | "scr") {
        let exe = exe_target(target);
        let dir = exe_dir(Path::new(&exe));
        let cmdline = quoted_arg(&exe);
        if manifest::ui_access_exe(Path::new(&exe)) {
            // only the shell's AppInfo service can grant UIAccess; CreateProcess makes such an app exit at once (#4011)
            return Some(ProgramAction::UiAccess { exe });
        }
        return Some(if is_elevated {
            ProgramAction::SessionToken { cmdline, cwd: dir }
        } else {
            ProgramAction::CreateProcessOrShell { cmdline, target: exe, cwd: dir }
        });
    }
    if matches!(ext.as_str(), "bat" | "cmd" | "msc") && is_elevated {
        // never with the caller's admin rights: no ShellExecute fallback here
        let line = script_line(&exe_target("cmd.exe"), &exe_target(target), ext == "msc");
        return Some(ProgramAction::SessionToken { cmdline: line, cwd: None });
    }
    Some(if is_elevated {
        ProgramAction::Explorer { exe: system_program("explorer.exe"), target: target.to_string() }
    } else {
        ProgramAction::ShellExecute { file: target.to_string(), args: String::new() }
    })
}
