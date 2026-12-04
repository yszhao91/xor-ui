//! 输入本地事务历史；参考 egui 0.36.2 的文本/光标快照及编辑分组语义。
//! 不持有领域文档，不调用场景 Undo；内存和条目均有界，密码不记录明文快照。

use super::*;
use std::collections::VecDeque;
use std::sync::Arc;
use web_time::{Duration, Instant};

const MAX_EDITS: usize = 64;
const MAX_BYTES: usize = 4 * 1024 * 1024;
#[path = "saved_normalization.rs"]
mod saved_normalization;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct EditSnapshot {
    text: Arc<str>,
    cursor: usize,
    selection: Option<(usize, usize)>,
    anchor: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EditKind {
    Typing,
    Backspace,
    Delete,
    Atomic,
}

#[derive(Debug, Clone)]
struct Edit {
    before: EditSnapshot,
    after: EditSnapshot,
}

impl Edit {
    fn bytes(&self) -> usize {
        self.before.text.len().saturating_add(self.after.text.len())
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct TextHistory {
    undo: VecDeque<Edit>,
    redo: Vec<Edit>,
    group: Option<(EditKind, Instant, Instant)>,
}

impl TextHistory {
    pub(super) fn break_group(&mut self) {
        self.group = None;
    }

    fn record(&mut self, before: EditSnapshot, after: EditSnapshot, kind: EditKind, now: Instant) {
        if before.text == after.text {
            return;
        }
        self.redo.clear();
        let merge = kind != EditKind::Atomic
            && self.group.is_some_and(|(previous, start, last)| {
                previous == kind
                    && now.saturating_duration_since(last) < Duration::from_secs(1)
                    && now.saturating_duration_since(start) < Duration::from_secs(5)
            })
            && self.undo.back().is_some_and(|edit| edit.after == before);
        if merge {
            self.undo.back_mut().expect("已核对最后编辑").after = after;
        } else {
            self.undo.push_back(Edit { before, after });
        }
        let start = if merge { self.group.unwrap().1 } else { now };
        self.group = (kind != EditKind::Atomic).then_some((kind, start, now));
        let mut bytes = self.undo.iter().map(Edit::bytes).sum::<usize>();
        while self.undo.len() > MAX_EDITS || bytes > MAX_BYTES {
            if let Some(edit) = self.undo.pop_front() {
                bytes = bytes.saturating_sub(edit.bytes());
            } else {
                break;
            }
        }
    }

    fn undo(&mut self) -> Option<EditSnapshot> {
        self.break_group();
        let edit = self.undo.pop_back()?;
        let snapshot = edit.before.clone();
        self.redo.push(edit);
        Some(snapshot)
    }

    fn redo(&mut self) -> Option<EditSnapshot> {
        self.break_group();
        let edit = self.redo.pop()?;
        let snapshot = edit.after.clone();
        self.undo.push_back(edit);
        Some(snapshot)
    }
}

impl Input {
    pub(super) fn edit_snapshot(&self) -> EditSnapshot {
        EditSnapshot {
            text: Arc::from(self.config.value.as_str()),
            cursor: self.cursor_position,
            selection: self.selection_range,
            anchor: self.selection_anchor,
        }
    }

    pub(super) fn record_edit(&mut self, before: EditSnapshot, kind: EditKind) {
        if before.text.as_ref() != self.value() {
            self.click_selection = Default::default();
        }
        if self.config.input_type != InputType::Password {
            self.history
                .record(before, self.edit_snapshot(), kind, Instant::now());
        }
    }

    fn restore_edit(&mut self, snapshot: EditSnapshot) {
        self.replace_content_value(snapshot.text.to_string());
        self.text_graphemes = split_graphemes(&self.config.value);
        self.cursor_position = snapshot.cursor.min(self.text_graphemes.len());
        self.selection_range = snapshot.selection;
        self.selection_anchor = snapshot.anchor;
        self.pointer_selection_anchor = None;
        self.click_selection = Default::default();
        self.ime_state = ImeState::default();
        self.textarea.invalidate();
    }

    /// 撤销本输入中的草稿编辑，恢复文本、光标及选区；不修改场景文档历史。
    pub fn undo_text(&mut self) -> bool {
        if self.config.read_only || self.config.input_type == InputType::Password {
            return false;
        }
        if self
            .history
            .undo
            .back()
            .is_some_and(|edit| edit.after.text.as_ref() != self.value())
        {
            self.history = TextHistory::default();
            return false;
        }
        if let Some(snapshot) = self.history.undo() {
            self.restore_edit(snapshot);
            true
        } else {
            false
        }
    }

    /// 当前草稿是否拥有可撤销的本地编辑；供菜单按真实状态投影。
    pub fn can_undo_text(&self) -> bool {
        !self.config.read_only
            && self.config.input_type != InputType::Password
            && self
                .history
                .undo
                .back()
                .is_some_and(|edit| edit.after.text.as_ref() == self.value())
    }

    /// 当前草稿是否仍处于可重做分支，不把失效历史显示为可用动作。
    pub fn can_redo_text(&self) -> bool {
        !self.config.read_only
            && self.config.input_type != InputType::Password
            && self
                .history
                .redo
                .last()
                .is_some_and(|edit| edit.before.text.as_ref() == self.value())
    }

    /// 重做本地文本编辑；产生新编辑后旧重做分支自动失效。
    pub fn redo_text(&mut self) -> bool {
        if self.config.read_only || self.config.input_type == InputType::Password {
            return false;
        }
        if self
            .history
            .redo
            .last()
            .is_some_and(|edit| edit.before.text.as_ref() != self.value())
        {
            self.history = TextHistory::default();
            return false;
        }
        if let Some(snapshot) = self.history.redo() {
            self.restore_edit(snapshot);
            true
        } else {
            false
        }
    }

    pub(super) fn handle_editing_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.config.input_type == InputType::Password {
            self.history = TextHistory::default();
        }
        let kind = edit_kind(event);
        if kind.is_none()
            && (event.pointer_phase() == Some(PointerPhase::Down)
                || matches!(event, UiEvent::Keyboard(key) if key.is_down())
                || matches!(
                    event,
                    UiEvent::Focus(_) | UiEvent::Blur(_) | UiEvent::Ime(_)
                ))
        {
            self.history.break_group();
        }
        let before = kind
            .filter(|_| !self.config.read_only && self.config.input_type != InputType::Password)
            .map(|_| self.edit_snapshot());
        let propagation = self.handle_input_event(ctx, event);
        if let Some(before) = before {
            let kind = if before.selection.is_some() {
                EditKind::Atomic
            } else {
                kind.unwrap()
            };
            self.record_edit(before, kind);
        }
        propagation
    }

    pub(in crate::data_entry::input) fn update_ime_candidate_area(
        &mut self,
        ctx: &mut crate::core::EventCtx,
    ) {
        if self.config.read_only {
            ctx.clear_ime_candidate_area();
        } else {
            ctx.set_ime_candidate_area(self.ime_candidate_area());
        }
    }
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;

fn edit_kind(event: &UiEvent) -> Option<EditKind> {
    match event {
        UiEvent::Text(_) => Some(EditKind::Typing),
        UiEvent::Ime(ImeEvent::Commit(_))
        | UiEvent::Clipboard(ClipboardEvent::Paste(_) | ClipboardEvent::Cut) => {
            Some(EditKind::Atomic)
        }
        UiEvent::Keyboard(key) if key.is_down() => match key.key {
            KeyCode::Backspace => Some(EditKind::Backspace),
            KeyCode::Delete => Some(EditKind::Delete),
            KeyCode::Space if !key.ctrl && !key.meta && !key.alt => Some(EditKind::Typing),
            KeyCode::Enter => Some(EditKind::Atomic),
            KeyCode::X if key.ctrl || key.meta => Some(EditKind::Atomic),
            _ => None,
        },
        _ if event.is_primary_pointer_event(PointerPhase::Click) => Some(EditKind::Atomic),
        _ => None,
    }
}
