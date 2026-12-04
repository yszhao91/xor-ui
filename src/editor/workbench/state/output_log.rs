//! 编辑器与运行时持续日志的过滤、搜索和滚动状态。

use super::super::{EditorConsoleEntry, EditorConsoleLevel};

const MAX_LOG_ENTRIES: usize = 2_048;
mod editing;
mod rows;
mod selection;
pub(in crate::editor::workbench) use rows::LogRow;
pub(in crate::editor::workbench) use selection::{LogCursor, LogSelection};

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct OutputLogSession {
    edit_target: editing::LogEditTarget,
    entries: Vec<EditorConsoleEntry>,
    visible_levels: [bool; 3],
    scroll_rows: usize,
    follow_tail: bool,
    pub selection: LogSelection,
    pub scale_factor: f32,
    cancelled_drag: bool,
}

impl Default for OutputLogSession {
    fn default() -> Self {
        Self {
            edit_target: Default::default(),
            entries: Vec::new(),
            visible_levels: [true; 3],
            scroll_rows: 0,
            follow_tail: true,
            selection: LogSelection::default(),
            scale_factor: 1.0,
            cancelled_drag: false,
        }
    }
}

impl OutputLogSession {
    pub(in crate::editor::workbench) fn entries(&self) -> &[EditorConsoleEntry] {
        &self.entries
    }

    pub(in crate::editor::workbench) fn push(&mut self, entry: EditorConsoleEntry) {
        let added_rows = entry.message.lines().count().max(1);
        self.entries.push(entry);
        if self.entries.len() > MAX_LOG_ENTRIES {
            let overflow = self.entries.len() - MAX_LOG_ENTRIES;
            self.entries.drain(0..overflow);
            self.invalidate_selection();
        }
        if self.follow_tail {
            self.scroll_rows = 0;
        } else {
            self.scroll_rows = self.scroll_rows.saturating_add(added_rows);
        }
    }

    pub(in crate::editor::workbench) fn clear(&mut self) {
        self.entries.clear();
        self.invalidate_selection();
        self.scroll_rows = 0;
    }

    pub(in crate::editor::workbench) fn is_level_visible(&self, level: EditorConsoleLevel) -> bool {
        self.visible_levels[level_index(level)]
    }

    pub(in crate::editor::workbench) fn toggle_level(&mut self, level: EditorConsoleLevel) {
        let index = level_index(level);
        self.visible_levels[index] = !self.visible_levels[index];
        self.invalidate_selection();
        self.scroll_rows = 0;
    }

    pub(in crate::editor::workbench) fn follow_tail(&self) -> bool {
        self.follow_tail
    }

    pub(in crate::editor::workbench) fn toggle_follow_tail(&mut self) {
        self.follow_tail = !self.follow_tail;
        if self.follow_tail {
            self.scroll_rows = 0;
        }
    }

    pub(in crate::editor::workbench) fn reset_scroll(&mut self) {
        self.scroll_rows = 0;
        self.invalidate_selection();
    }

    pub(in crate::editor::workbench) fn scroll_rows(&self) -> usize {
        self.scroll_rows
    }

    pub(in crate::editor::workbench) fn matches(
        &self,
        entry: &EditorConsoleEntry,
        query: &str,
    ) -> bool {
        if !self.is_level_visible(entry.level) {
            return false;
        }
        let query = query.trim().to_lowercase();
        query.is_empty()
            || entry.source.to_lowercase().contains(&query)
            || entry.message.to_lowercase().contains(&query)
    }

    pub(in crate::editor::workbench) fn visible_line_count(&self, query: &str) -> usize {
        self.entries
            .iter()
            .filter(|entry| self.matches(entry, query))
            .map(|entry| entry.message.lines().count().max(1))
            .sum()
    }

    pub(in crate::editor::workbench) fn clamp_scroll(&mut self, visible_rows: usize, query: &str) {
        self.scroll_rows = self
            .scroll_rows
            .min(self.visible_line_count(query).saturating_sub(visible_rows));
    }

    pub(in crate::editor::workbench) fn set_scroll_rows(
        &mut self,
        rows: usize,
        visible_rows: usize,
        query: &str,
    ) {
        self.scroll_rows = rows.min(self.visible_line_count(query).saturating_sub(visible_rows));
        self.follow_tail = self.scroll_rows == 0;
    }
}

fn level_index(level: EditorConsoleLevel) -> usize {
    match level {
        EditorConsoleLevel::Info => 0,
        EditorConsoleLevel::Warning => 1,
        EditorConsoleLevel::Error => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_log_filters_searches_and_preserves_manual_scroll() {
        let mut log = OutputLogSession::default();
        log.push(EditorConsoleEntry::new(
            "Renderer",
            "surface ready",
            EditorConsoleLevel::Info,
        ));
        log.push(EditorConsoleEntry::new(
            "Asset",
            "texture missing",
            EditorConsoleLevel::Warning,
        ));
        assert_eq!(log.visible_line_count(""), 2);
        assert_eq!(log.visible_line_count("texture"), 1);

        log.toggle_level(EditorConsoleLevel::Warning);
        assert_eq!(log.visible_line_count(""), 1);
        log.toggle_level(EditorConsoleLevel::Warning);
        log.set_scroll_rows(1, 1, "");
        assert!(!log.follow_tail());

        log.push(EditorConsoleEntry::new(
            "Runtime",
            "frame complete",
            EditorConsoleLevel::Info,
        ));
        assert!(log.scroll_rows() > 0);
        log.toggle_follow_tail();
        assert!(log.follow_tail());
        assert_eq!(log.scroll_rows(), 0);
    }
}
