//! Writer规范化当前内容，只修正历史边界，不制造第二条用户编辑或清空撤销栈。
use super::*;
impl Input {
    pub(crate) fn reconcile_saved_text(&mut self, expected: &str, content: &str) -> bool {
        if self.value() != expected || self.has_ime_preedit() || self.config.read_only {
            return false;
        }
        if expected == content {
            return false;
        }
        let before = self.edit_snapshot();
        let mut after = before.clone();
        after.text = Arc::from(content);
        let length = content.graphemes(true).count();
        after.cursor = after.cursor.min(length);
        after.selection = after.selection.and_then(|(a, b)| {
            let (a, b) = (a.min(length), b.min(length));
            (a != b).then_some((a, b))
        });
        after.anchor = after.anchor.map(|a| a.min(length));
        if let Some(edit) = self.history.undo.back_mut()
            && edit.after.text == before.text
        {
            edit.after = after.clone();
        }
        if let Some(edit) = self.history.redo.last_mut()
            && edit.before.text == before.text
        {
            edit.before = after.clone();
        }
        self.restore_edit(after);
        self.history.break_group();
        // 规范化也纳入原历史字节上限；不新增缓存或无界正文副本。
        while self
            .history
            .undo
            .iter()
            .chain(&self.history.redo)
            .map(Edit::bytes)
            .sum::<usize>()
            > MAX_BYTES
        {
            if self.history.undo.pop_front().is_none() {
                self.history.redo.remove(0);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalization_coalesces_one_edit_preserves_redo_and_rejects_stale_content() {
        let mut input = Input::new(InputConfig::new().value("original"));
        input.replace_grapheme_range(0, 8, "edited").unwrap();
        assert!(input.reconcile_saved_text("edited", "canonical"));
        assert_eq!(input.history.undo.len(), 1);
        assert!(input.undo_text());
        assert_eq!(input.value(), "original");
        assert!(input.reconcile_saved_text("original", "original-saved"));
        assert!(input.redo_text());
        assert_eq!(input.value(), "canonical");
        assert!(!input.reconcile_saved_text("stale", "lost"));
        assert_eq!(input.value(), "canonical");
    }
}
