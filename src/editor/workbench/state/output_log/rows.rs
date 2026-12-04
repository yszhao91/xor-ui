//! 日志行借用原始日志，筛选和绘制不复制整份文本。
use super::*;

#[derive(Clone, Copy)]
pub(in crate::editor::workbench) struct LogRow<'a> {
    pub source: &'a str,
    pub message: &'a str,
    pub level: EditorConsoleLevel,
}
impl LogRow<'_> {
    pub fn text(self) -> String {
        if self.source.is_empty() {
            self.message.to_string()
        } else {
            format!("{}\t{}", self.source, self.message)
        }
    }
    pub fn len(self) -> usize {
        self.message.len()
            + if self.source.is_empty() {
                0
            } else {
                self.source.len() + 1
            }
    }
}
impl OutputLogSession {
    pub(in crate::editor::workbench) fn rows<'a>(
        &'a self,
        query: &'a str,
    ) -> impl Iterator<Item = LogRow<'a>> + 'a {
        self.entries
            .iter()
            .filter(move |entry| self.matches(entry, query))
            .flat_map(|entry| {
                let empty = entry.message.is_empty().then_some("");
                entry
                    .message
                    .lines()
                    .chain(empty)
                    .enumerate()
                    .map(move |(index, message)| LogRow {
                        source: if index == 0 { &entry.source } else { "" },
                        message,
                        level: entry.level,
                    })
            })
    }
}
