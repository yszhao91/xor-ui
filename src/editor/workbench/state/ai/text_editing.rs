//! AI 选文沿原 Markdown 派生布局读取，输出仍交给同一 EventCtx 剪贴板执行器。
use super::AiTranscriptViewState;
use crate::core::{ClipboardEvent, EditCommand, EventCtx, KeyCode, TextEditState, UiEvent};

impl AiTranscriptViewState {
    pub(super) fn transcript_edit_state(&self) -> TextEditState {
        let selected = self.selection.as_ref().filter(|selection| {
            self.cache
                .get(&selection.cache_key)
                .and_then(crate::MarkdownCache::layout)
                .is_some()
        });
        TextEditState {
            copy: selected.is_some_and(|selected| !selected.range.is_empty()),
            select_all: selected.is_some(),
            ..Default::default()
        }
    }
    pub(in crate::editor::workbench) fn selected_text(&self) -> Option<String> {
        let selected = self
            .selection
            .as_ref()
            .filter(|selected| !selected.range.is_empty())?;
        let text = self
            .cache
            .get(&selected.cache_key)?
            .layout()?
            .selected_text(selected.range);
        (!text.is_empty()).then_some(text)
    }
    /// 菜单、平台 Copy 与快捷键共用原选区；不建立消息副本或独立 OS 执行器。
    pub(in crate::editor::workbench) fn dispatch_text_edit(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> bool {
        if !ctx.has_focus(self.edit_target_id()) {
            return false;
        }
        let command = match event {
            UiEvent::Edit(command) => *command,
            UiEvent::Clipboard(ClipboardEvent::Copy) => EditCommand::Copy,
            UiEvent::Clipboard(_) => return true,
            UiEvent::Text(_) | UiEvent::Ime(_) => return true,
            UiEvent::Keyboard(key) if key.is_down() => {
                if (key.ctrl || key.meta) && !key.alt {
                    match key.key {
                        KeyCode::C => EditCommand::Copy,
                        KeyCode::A => EditCommand::SelectAll,
                        KeyCode::X | KeyCode::V | KeyCode::Z | KeyCode::Y => return true,
                        _ => return false,
                    }
                } else {
                    return matches!(key.key, KeyCode::Delete | KeyCode::Backspace);
                }
            }
            _ => return false,
        };
        match command {
            EditCommand::Copy => {
                if let Some(text) = self.selected_text() {
                    ctx.write_clipboard_text(text);
                }
            }
            EditCommand::SelectAll if self.transcript_edit_state().select_all => {
                if let Some(selected) = &mut self.selection {
                    // 保持原单消息 Markdown 选择语义；跨消息选择需独立扩展原范围。
                    selected.range.anchor = 0;
                    selected.range.cursor = usize::MAX;
                    ctx.request_redraw();
                }
            }
            _ => {}
        }
        true
    }
}
