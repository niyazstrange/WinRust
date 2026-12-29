use super::*;

pub(crate) fn undo_copies(h: isize, items: &[CopyRecord]) -> (Recycled, std::collections::HashSet<PathBuf>) {
    let mut skipped = std::collections::HashSet::new();
    let result = modal(h, recycle_title(), |p| {
        let _ole = match OleGuard::init() {
            Ok(g) => g,
            Err(e) => return Recycled::empty(crate::sh::Outcome::Failed(e)),
        };
        recycle_copies(items, p, &mut skipped, |src| crate::sh::delete_recycle(h as _, std::slice::from_ref(src), false, p.clone()))
    });
    (result, skipped)
}

pub(super) fn recycle_copies(items: &[CopyRecord], p: &Progress, retired: &mut std::collections::HashSet<PathBuf>, mut delete: impl FnMut(&PathBuf) -> crate::sh::DeleteResult) -> Recycled {
    use crate::sh::{DeleteResult, Outcome};
    let index: std::collections::HashMap<_, _> = items.iter().map(|item| (&item.dst, item)).collect();
    let paths: Vec<_> = items.iter().map(|item| item.dst.clone()).collect();
    let mut skipped = None;
    let mut completed = Vec::new();
    let mut result = recycle_with(&paths, p, |path| {
        // Also recheck after every retry of a locked file, not just at the start of the batch.
        if index.get(path).is_some_and(|item| item.unchanged(|| p.wait())) {
            let r = delete(path);
            // The shell may report a different spelling or omit the original path. Only a
            // verified attempt can become redoable, never an item already missing before Undo.
            if r.deleted.iter().any(|d| crate::pins::same_path(d, path)) || (matches!(r.outcome, Outcome::Done)
                && matches!(crate::exact::symlink_metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound)) {
                completed.push(path.clone());
            }
            return r;
        }
        if p.cancelled() { return DeleteResult { outcome: Outcome::Cancelled, new_paths: vec![], deleted: vec![], locked: None }; }
        // A stale record must not block every older Ctrl+Z. Shell failures and cancellation remain retryable.
        retired.insert(path.clone());
        if !matches!(crate::exact::symlink_metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound) {
            skipped.get_or_insert_with(|| path.clone());
        }
        DeleteResult { outcome: Outcome::Done, new_paths: vec![], deleted: vec![], locked: None }
    });
    result.deleted = completed;
    if let Some(path) = skipped {
        let message = tf!("Копия изменилась или её не удалось проверить. Сохранено: {}", "Copy changed or could not be verified. Kept: {}", ja: "コピーが変更されたか確認できないため保持しました: {}", pt: "Cópia alterada ou não verificada. Mantida: {}", zh: "副本已更改或无法验证，已保留：{}", cs: "Kopie se změnila nebo ji nelze ověřit. Zachováno: {}", es: "La copia cambió o no se pudo verificar. Se conservó: {}", de: "Kopie geändert oder nicht überprüfbar. Beibehalten: {}", fr: "Copie modifiée ou invérifiable. Conservée : {}", tr: "Kopya değişti veya doğrulanamadı. Korundu: {}", tw: "副本已變更或無法驗證，已保留：{}", ko: "복사본이 변경되었거나 확인할 수 없어 유지했습니다: {}", uk: "Копію змінено або не вдалося перевірити. Збережено: {}", ar: "تغيّرت النسخة أو تعذّر التحقق منها. تم الاحتفاظ بها: {}", pl: "Kopia zmieniła się lub nie udało się jej sprawdzić. Zachowano: {}", path.display());
        result.outcome = Outcome::Failed(match result.outcome {
            Outcome::Failed(e) => format!("{message}\n{e}"),
            _ => message,
        });
    }
    result
}
