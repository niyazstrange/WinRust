use super::*;

/// The executable token of a command line (unquoted) and the rest, trimmed.
pub fn split_exe(c: &str) -> Option<(&str, &str)> {
    let c = c.trim();
    if let Some(stripped) = c.strip_prefix('"') {
        stripped.find('"').map(|i| (&stripped[..i], stripped[i + 1..].trim()))
    } else {
        Some(match c.find(char::is_whitespace) {
            Some(i) => (&c[..i], c[i..].trim()),
            None => (c, ""),
        })
    }
}

/// Whether the token names the explorer.exe executable (its last path element).
pub(super) fn is_explorer(exe: &str) -> bool {
    exe.rsplit(['\\', '/']).next().unwrap_or(exe).eq_ignore_ascii_case("explorer.exe")
}

/// Whether `rest` contains only simple shell switches (no path, comma, or colon).
pub(super) fn is_shell_args(rest: &str) -> bool {
    rest.split_whitespace().all(|tok| {
        tok.strip_prefix('/').is_some_and(|name| !name.is_empty() && !name.contains([',', '\\', '/', ':', '"']))
    })
}

/// An explorer.exe started with no path: the one that runs as the shell. Folder windows (started with a path) and the COM host
/// (`/factory ... -Embedding`) are other explorer.exe processes and must stay while their window is open.
pub(super) fn is_shell_cmdline(c: &str) -> bool {
    split_exe(c).is_some_and(|(exe, rest)| is_explorer(exe) && is_shell_args(rest))
}

/// An explorer.exe that is not the shell: a folder window (a path, `/e,`, `/select,`) or the COM host a folder open starts
/// (`/factory,{...} -Embedding`). Windows starts one process per such command, and the process outlives its window when
/// the window is closed from outside (#1957).
pub(super) fn is_folder_host_cmdline(c: &str) -> bool {
    split_exe(c).is_some_and(|(exe, rest)| is_explorer(exe) && !is_shell_args(rest))
}

/// Whether `path` is the real Windows `explorer.exe` under `%SystemRoot%`.
pub(super) fn is_windows_explorer_path(path: &str) -> bool {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    path.eq_ignore_ascii_case(&format!(r"{}\explorer.exe", root.trim_end_matches('\\')))
}

/// Whether `pid` is such a folder host: the real `%SystemRoot%\explorer.exe` whose command line is not the shell's.
pub fn is_folder_host(pid: u32) -> bool {
    exe_path(pid).is_some_and(|p| is_windows_explorer_path(&p)) && cmdline(pid).is_some_and(|c| is_folder_host_cmdline(&c))
}

/// Verifies `pid` is a Windows folder host and terminates it using the same process handle (no PID-reuse race).
pub fn kill_folder_host(pid: u32) -> bool {
    use windows_sys::Win32::System::Threading::QueryFullProcessImageNameW;
    unsafe {
        let h = OpenProcess(0x0411, 0, pid); // TERMINATE | QUERY_INFORMATION | VM_READ
        if h.is_null() {
            return false;
        }
        let (mut b, mut n) = ([0u16; 520], 520u32);
        let ok = QueryFullProcessImageNameW(h, 0, b.as_mut_ptr(), &mut n) != 0
            && is_windows_explorer_path(&String::from_utf16_lossy(&b[..n as usize]))
            && cmdline_handle(h).is_some_and(|c| is_folder_host_cmdline(&c));
        if ok {
            TerminateProcess(h, 1);
        }
        CloseHandle(h);
        ok
    }
}
