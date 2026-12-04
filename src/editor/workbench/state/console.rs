//! 编辑器 Console 的有界会话状态。

use super::super::EditorConsoleEntry;
use xor_ui::Input;

const MAX_ENTRIES: usize = 512;
const MAX_HISTORY: usize = 256;

#[derive(Debug, Clone, Default)]
pub(in crate::editor::workbench) struct ConsoleSession {
    entries: Vec<EditorConsoleEntry>,
    history: Vec<String>,
    history_cursor: Option<usize>,
    history_draft: String,
    last_command: Option<String>,
    scroll_rows: usize,
}

impl ConsoleSession {
    pub(in crate::editor::workbench) fn entries(&self) -> &[EditorConsoleEntry] {
        &self.entries
    }

    pub(in crate::editor::workbench) fn history(&self) -> &[String] {
        &self.history
    }

    #[cfg(test)]
    pub(in crate::editor::workbench) fn last_command(&self) -> Option<&str> {
        self.last_command.as_deref()
    }

    pub(in crate::editor::workbench) fn scroll_rows(&self) -> usize {
        self.scroll_rows
    }

    pub(in crate::editor::workbench) fn push_output(&mut self, entry: EditorConsoleEntry) {
        self.push_entry(entry);
    }

    /// 保留菜单、Inspector 等上下文动作的最近值，但不污染交互式 transcript。
    pub(in crate::editor::workbench) fn record_context_command(&mut self, command: String) {
        self.last_command = Some(command);
    }

    /// 提交当前输入，写入可见回显与历史，并返回交给宿主执行的命令。
    pub(in crate::editor::workbench) fn submit(&mut self, input: &mut Input) -> Option<String> {
        let command = input.value().trim().to_string();
        if command.is_empty() {
            return None;
        }
        if self.history.last() != Some(&command) {
            self.history.push(command.clone());
            if self.history.len() > MAX_HISTORY {
                self.history.remove(0);
            }
        }
        self.history_cursor = None;
        self.history_draft.clear();
        self.last_command = Some(command.clone());
        self.push_entry(EditorConsoleEntry::command(command.clone()));
        input.set_value("");
        Some(command)
    }

    pub(in crate::editor::workbench) fn history_previous(&mut self, input: &mut Input) -> bool {
        if self.history.is_empty() {
            return false;
        }
        let index = match self.history_cursor {
            Some(index) => index.saturating_sub(1),
            None => {
                self.history_draft = input.value().to_string();
                self.history.len() - 1
            }
        };
        self.history_cursor = Some(index);
        input.set_value(self.history[index].clone());
        true
    }

    pub(in crate::editor::workbench) fn history_next(&mut self, input: &mut Input) -> bool {
        let Some(index) = self.history_cursor else {
            return false;
        };
        if index + 1 < self.history.len() {
            let next = index + 1;
            self.history_cursor = Some(next);
            input.set_value(self.history[next].clone());
        } else {
            self.history_cursor = None;
            input.set_value(std::mem::take(&mut self.history_draft));
        }
        true
    }

    pub(in crate::editor::workbench) fn clear_entries(&mut self) {
        self.entries.clear();
        self.scroll_rows = 0;
    }

    pub(in crate::editor::workbench) fn visible_line_count(&self) -> usize {
        self.entries
            .iter()
            .map(|entry| entry.message.lines().count().max(1))
            .sum()
    }

    pub(in crate::editor::workbench) fn set_scroll_rows(
        &mut self,
        rows: usize,
        visible_rows: usize,
    ) {
        self.scroll_rows = rows.min(self.visible_line_count().saturating_sub(visible_rows));
    }

    fn push_entry(&mut self, entry: EditorConsoleEntry) {
        self.entries.push(entry);
        if self.entries.len() > MAX_ENTRIES {
            let overflow = self.entries.len() - MAX_ENTRIES;
            self.entries.drain(0..overflow);
        }
        // 新结果必须立即可见，不能停留在旧日志位置。
        self.scroll_rows = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::workbench::EditorConsoleEntryKind;
    use xor_ui::InputConfig;

    #[test]
    fn submit_history_navigation_and_clear_form_one_console_session() {
        let mut session = ConsoleSession::default();
        let mut input = Input::new(InputConfig::new());
        input.set_value("scene.query --components");

        assert_eq!(
            session.submit(&mut input).as_deref(),
            Some("scene.query --components")
        );
        assert!(input.value().is_empty());
        assert_eq!(session.history(), &["scene.query --components"]);
        assert_eq!(session.entries()[0].kind, EditorConsoleEntryKind::Command);

        input.set_value("draft");
        assert!(session.history_previous(&mut input));
        assert_eq!(input.value(), "scene.query --components");
        assert!(session.history_next(&mut input));
        assert_eq!(input.value(), "draft");

        session.clear_entries();
        assert!(session.entries().is_empty());
        assert_eq!(session.history(), &["scene.query --components"]);
    }
}
