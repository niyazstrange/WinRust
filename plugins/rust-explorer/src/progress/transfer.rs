//! Tiny, path-free updates to Smooth. The existing job timer and Shell callbacks
//! supply progress. Never wait for a receiver, even if the shell is busy.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

pub(crate) struct Transfer {
    owner: isize,
    tag: usize,
    last: AtomicU32,
}

impl Transfer {
    pub(crate) fn start(owner: isize, moving: bool) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        let id = NEXT.fetch_add(1, Relaxed) & 0xffff;
        let job = Self { owner, tag: (id as usize) << 16 | (moving as usize) << 8, last: AtomicU32::new(0) };
        job.post(0x200);
        job
    }

    fn post(&self, value: usize) {
        // WM_APP + 0x360: [16-bit job, flags, percent], owner HWND.
        unsafe {
            let host = FindWindowW(windows_sys::w!("SmoothShellHost"), std::ptr::null());
            if !host.is_null() {
                PostMessageW(host, 0x8360, self.tag | value, self.owner);
            }
        }
    }

    pub(crate) fn update(&self, percent: u32) {
        let percent = percent.min(100);
        if self.last.swap(percent, Relaxed) != percent { self.post(percent as usize); }
    }

    pub(crate) fn finish(&self, ok: bool) {
        self.post(if ok { 0x400 | 100 } else { 0x800 });
    }
}

// Only one fast operation can own the progress dialog at a time. Its timer
// runs on the window thread, including while a conflict prompt is open.
thread_local! {
    static FAST: std::cell::RefCell<Option<Transfer>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn fast_transfer(owner: isize, moving: bool) {
    FAST.with_borrow_mut(|slot| *slot = Some(Transfer::start(owner, moving)));
}

pub(super) fn update(percent: u32) {
    FAST.with_borrow(|job| { if let Some(job) = job { job.update(percent); } });
}

pub(super) fn finish(ok: bool) {
    if let Some(job) = FAST.take() { job.finish(ok); }
}
