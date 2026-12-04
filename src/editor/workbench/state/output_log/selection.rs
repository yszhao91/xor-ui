//! 选区只保存过滤后行号及 UTF-8 字节位置，日志仍由原会话持有。
use super::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::editor::workbench) struct LogCursor {
    pub row: usize,
    pub byte: usize,
}
#[derive(Debug, Clone, Default)]
pub(in crate::editor::workbench) struct LogSelection {
    /// 行号/字节位置所属的原查询，筛选变化不能把选区转交其它行。
    pub source_query: String,
    pub anchor: LogCursor,
    pub cursor: LogCursor,
    pub active: bool,
    pub dragging: bool,
    pub suppress_click: bool,
}
impl LogSelection {
    pub fn range(&self) -> (LogCursor, LogCursor) {
        (self.anchor.min(self.cursor), self.anchor.max(self.cursor))
    }
}
impl OutputLogSession {
    pub(super) fn invalidate_selection(&mut self) {
        self.cancelled_drag |= self.selection.dragging;
        self.selection = LogSelection::default();
    }
    pub(in crate::editor::workbench) fn take_cancelled_drag(&mut self) -> bool {
        std::mem::take(&mut self.cancelled_drag)
    }
    pub(in crate::editor::workbench) fn selected_text(&self, query: &str) -> Option<String> {
        if query != self.selection.source_query {
            return None;
        }
        let (start, end) = self.selection.range();
        if start == end {
            return None;
        }
        let mut lines = Vec::new();
        for (index, row) in self
            .rows(query)
            .enumerate()
            .skip(start.row)
            .take(end.row - start.row + 1)
        {
            let text = row.text();
            let a = if index == start.row {
                start.byte.min(text.len())
            } else {
                0
            };
            let b = if index == end.row {
                end.byte.min(text.len())
            } else {
                text.len()
            };
            lines.push(text.get(a..b)?.to_string());
        }
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
    pub(in crate::editor::workbench) fn select_all(&mut self, query: &str) {
        self.pause_follow();
        let end = self
            .rows(query)
            .enumerate()
            .last()
            .map(|(row, line)| LogCursor {
                row,
                byte: line.len(),
            })
            .unwrap_or_default();
        self.selection = LogSelection {
            source_query: query.to_owned(),
            cursor: end,
            active: true,
            ..Default::default()
        };
    }
    pub(in crate::editor::workbench) fn pause_follow(&mut self) {
        self.follow_tail = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trimming_log_cancels_stale_selection_and_pending_capture() {
        let mut log = OutputLogSession::default();
        for _ in 0..MAX_LOG_ENTRIES {
            log.push(EditorConsoleEntry::new(
                "Engine",
                "保留行",
                EditorConsoleLevel::Info,
            ));
        }
        log.select_all("");
        log.selection.dragging = true;
        log.push(EditorConsoleEntry::new(
            "Engine",
            "新增行",
            EditorConsoleLevel::Info,
        ));
        assert!(log.selected_text("").is_none());
        assert!(!log.selection.active);
        assert!(log.take_cancelled_drag());
        assert!(!log.take_cancelled_drag());
    }
}
