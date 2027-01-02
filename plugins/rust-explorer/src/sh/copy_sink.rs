//! Record what the shell actually copied, before the next item or conflict prompt.
use super::{Outcome, perform, portable::name_of};
use crate::undo::copies::Tracker;
use std::path::PathBuf;
use windows::{core::*, Win32::UI::Shell::*};

#[implement(IFileOperationProgressSink)]
struct CopySink {
    dir: PathBuf,
    tracker: Option<Tracker>,
    job: std::sync::Arc<crate::progress::Transfer>,
}

impl IFileOperationProgressSink_Impl for CopySink_Impl {
    fn PostCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, hr: HRESULT, new: Ref<IShellItem>) -> Result<()> {
        let Some(tracker) = &self.tracker else { return Ok(()) };
        if hr.is_ok() && hr != COPYENGINE_S_USER_IGNORED && hr != COPYENGINE_S_MERGE
            && let Some(path) = new.ok().ok().and_then(|it| unsafe { name_of(it, SIGDN_FILESYSPATH) }).map(PathBuf::from)
            {
            // by the number of parts: `dir` may be spelled short (8.3) and the new path in full
            let rel: PathBuf = path.components().skip(self.dir.components().count()).collect();
            tracker.copied(&rel, &path);
        }
        Ok(())
    }
    fn StartOperations(&self) -> Result<()> { Ok(()) }
    fn FinishOperations(&self, _: HRESULT) -> Result<()> { Ok(()) }
    fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn PostRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
    fn PreMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn PostMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
    fn PreCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn PreDeleteItem(&self, _: u32, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
    fn PostDeleteItem(&self, _: u32, _: Ref<IShellItem>, _: HRESULT, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
    fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn PostNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: &PCWSTR, _: u32, _: HRESULT, _: Ref<IShellItem>) -> Result<()> { Ok(()) }
    fn UpdateProgress(&self, total: u32, done: u32) -> Result<()> {
        if let Some(pct) = (100 * u64::from(done.min(total))).checked_div(u64::from(total)) {
            self.job.update(pct as u32);
        }
        Ok(())
    }
    fn ResetTimer(&self) -> Result<()> { Ok(()) }
    fn PauseTimer(&self) -> Result<()> { Ok(()) }
    fn ResumeTimer(&self) -> Result<()> { Ok(()) }
}

pub(super) unsafe fn run(fo: IFileOperation, dir: &std::path::Path, tracker: Option<&Tracker>, owner: isize, moving: bool) -> Outcome {
    let job = std::sync::Arc::new(crate::progress::Transfer::start(owner, moving));
    let sink: IFileOperationProgressSink = CopySink { dir: dir.to_owned(), tracker: tracker.cloned(), job: job.clone() }.into();
    // A provider without progress events gets no verified entries. Undo leaves them alone.
    unsafe {
        let cookie = fo.Advise(&sink).ok();
        let outcome = perform(fo.clone());
        if let Some(cookie) = cookie { let _ = fo.Unadvise(cookie); }
        job.finish(outcome == Outcome::Done);
        outcome
    }
}
