use super::*;

impl DropT {
    pub(super) fn light(&self, i: isize) {
        let old = self.lit.replace(i);
        if old == i { return; }
        let list = crate::ST.with_borrow(|st| st.list);
        for (row, state) in [(old, 0), (i, crate::LVIS_DROPHILITED)] {
            if row < 0 { continue; }
            let mut it: crate::LVITEMW = unsafe { std::mem::zeroed() };
            it.stateMask = crate::LVIS_DROPHILITED;
            it.state = state;
            crate::put(list, crate::LVM_SETITEMSTATE, row as usize, &it as *const _ as isize);
            crate::put(list, crate::LVM_REDRAWITEMS, row as usize, row);
        }
        if crate::desk() { unsafe { crate::desk_alpha::request_render(list) }; }
    }

    pub(super) fn sync_drop_hint(&self) {
        let ins = crate::desk::inserting();
        if ins == self.desc_set.get() { return; }
        if let Some(o) = self.data.borrow().as_ref() {
            super::super::drop_util::set_drop_description(o, ins, self.orig_desc.borrow().as_deref());
            self.desc_set.set(ins);
        }
    }
}
