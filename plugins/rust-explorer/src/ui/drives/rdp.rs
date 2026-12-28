//! RDP drives are resources of the Terminal Services redirector, not SMB shares.
//! The sidebar and This PC take snapshots. No provider call runs under the lock.
use super::{Drive, DRIVES, SIID_DRIVENET, network_drive, stock_icon};
use crate::{w, wstr};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{ERROR_NO_MORE_ITEMS, HANDLE};
use windows_sys::Win32::NetworkManagement::WNet::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_REMOTESESSION};

const SERVER: &str = r"\\tsclient";
const TIMEOUT: Duration = Duration::from_millis(900);
const REFRESH: Duration = Duration::from_secs(10);
const WNNC_NET_TERMSRV: u32 = 0x0036_0000;

#[derive(Default)]
struct Cache {
    shares: Vec<String>,
    started: Option<Instant>,
    busy: bool,
}

static CACHE: Mutex<Cache> = Mutex::new(Cache { shares: Vec::new(), started: None, busy: false });

pub(crate) fn shares() -> Vec<String> {
    if unsafe { GetSystemMetrics(SM_REMOTESESSION) } == 0 { return Vec::new(); }
    let mut cache = CACHE.lock().unwrap();
    if !cache.busy && cache.started.is_none_or(|t| t.elapsed() >= REFRESH) {
        let start = Instant::now();
        cache.started = Some(start);
        cache.busy = true;
        // WNet can block inside a provider. Allow one outstanding worker at most,
        // discard late results and never join it on a window thread.
        if std::thread::Builder::new().name("rdp-drives".into()).spawn(move || {
            let found = discover(start);
            let mut cache = CACHE.lock().unwrap();
            if start.elapsed() <= TIMEOUT {
                cache.shares = found;
            }
            cache.busy = false;
        }).is_err() {
            cache.busy = false;
        }
    }
    if cache.busy && cache.started.is_some_and(|t| t.elapsed() > TIMEOUT) {
        cache.shares.clear();
    }
    cache.shares.clone()
}

fn share(path: &str) -> Option<&str> {
    let (server, name) = path.trim_end_matches('\\').strip_prefix(r"\\")?.split_once('\\')?;
    (server.eq_ignore_ascii_case("tsclient") && !matches!(name, "" | "." | "..") && !name.contains(['\\', '/', ':'])).then_some(name)
}

struct Enumeration(HANDLE);
impl Drop for Enumeration {
    fn drop(&mut self) { unsafe { WNetCloseEnum(self.0); } }
}

// Each child is used while the parent enumeration buffer is still alive.
fn children(parent: *const NETRESOURCEW, start: Instant, mut visit: impl FnMut(&NETRESOURCEW, &str)) {
    if start.elapsed() > TIMEOUT { return; }
    let mut handle = std::ptr::null_mut();
    unsafe {
        if WNetOpenEnumW(RESOURCE_GLOBALNET, RESOURCETYPE_ANY, RESOURCEUSAGE_NONE, parent, &mut handle) != 0 { return; }
        let iter = Enumeration(handle);
        let mut buffer = vec![0usize; 65536 / size_of::<usize>()];
        while start.elapsed() <= TIMEOUT {
            let mut bytes = size_of_val(buffer.as_slice()) as u32;
            let mut count = u32::MAX;
            match WNetEnumResourceW(iter.0, &mut count, buffer.as_mut_ptr().cast(), &mut bytes) {
                ERROR_NO_MORE_ITEMS => break,
                0 if count > 0 && count as usize <= 65536 / size_of::<NETRESOURCEW>() => {}
                _ => break,
            }
            for item in std::slice::from_raw_parts(buffer.as_ptr().cast::<NETRESOURCEW>(), count as usize) {
                let remote = if item.lpRemoteName.is_null() { String::new() } else { wstr(item.lpRemoteName) };
                visit(item, &remote);
            }
        }
    }
}

fn discover(start: Instant) -> Vec<String> {
    let mut provider = [0u16; 256];
    let mut len = provider.len() as u32;
    let name = if unsafe { WNetGetProviderNameW(WNNC_NET_TERMSRV, provider.as_mut_ptr(), &mut len) } == 0 {
        wstr(provider.as_ptr())
    } else {
        "Microsoft Terminal Services".into()
    };
    let mut out = vec![];
    fn disk(out: &mut Vec<String>, item: &NETRESOURCEW, remote: &str) {
        if matches!(item.dwType, RESOURCETYPE_DISK | RESOURCETYPE_ANY)
            && let Some(label) = share(remote)
        {
            out.push(label.to_owned());
        }
    }
    // Go straight to the RDPNP server. Some redirectors require their own
    // container descriptors, so fall back to walking just that provider.
    let (mut provider, mut server) = (w(&name), w(SERVER));
    let root = NETRESOURCEW {
        dwScope: RESOURCE_GLOBALNET, dwType: RESOURCETYPE_ANY, dwDisplayType: 2, // RESOURCEDISPLAYTYPE_SERVER
        dwUsage: RESOURCEUSAGE_CONTAINER, lpRemoteName: server.as_mut_ptr(), lpProvider: provider.as_mut_ptr(),
        ..Default::default()
    };
    children(&root, start, |item, path| disk(&mut out, item, path));
    if out.is_empty() {
        children(std::ptr::null(), start, |network, remote| {
            if !remote.eq_ignore_ascii_case(&name) && (network.lpProvider.is_null() || !wstr(network.lpProvider).eq_ignore_ascii_case(&name)) { return; }
            children(network, start, |item, path| {
                if path.trim_end_matches('\\').eq_ignore_ascii_case(SERVER) {
                    children(item, start, |item, path| disk(&mut out, item, path));
                } else {
                    disk(&mut out, item, path);
                }
            });
        });
    }
    out.sort_by_key(|s| s.to_ascii_lowercase());
    out.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    out
}

pub(crate) fn rdp_changed() -> bool {
    let shares = shares();
    DRIVES.with_borrow(|ds| ds.iter().filter_map(|d| d.root.strip_prefix(r"\\tsclient\"))
        .map(|s| s.trim_end_matches('\\')).ne(shares.iter().map(String::as_str)))
}

pub(super) fn append(drives: &mut Vec<Drive>) {
    for name in shares() {
        let root = format!(r"\\tsclient\{name}\");
        let title = format!(r"{name} (\\tsclient)");
        drives.push(Drive { root, title, kind: network_drive(), cap: None, icon: SIID_DRIVENET, sys: stock_icon(SIID_DRIVENET) });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_direct_tsclient_children() {
        assert_eq!(super::share(r"\\TSCLIENT\C\"), Some("C"));
        assert_eq!(super::share(r"\\tsclient\Shared Folder"), Some("Shared Folder"));
        for path in [r"\\server\C", r"\\tsclient", r"\\tsclient\C\Users", r"\\tsclient\.."] {
            assert!(super::share(path).is_none());
        }
    }
}
