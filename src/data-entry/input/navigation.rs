//! Unicode 词导航与删除；所有位置仍使用原 Input 的扩展字素索引。
//! 借鉴 egui 的词边界处理，避免把组合字符/emoji 拆成字节或单个码点。

use super::*;

impl Input {
    fn word_boundary(&self, backwards: bool) -> usize {
        let cursor = self.cursor_position.min(self.text_graphemes.len());
        // 从光标向两侧遍历完整字素，Unicode 分词负责中文/标点/字母组合边界。
        let text = if backwards {
            self.text_graphemes[..cursor]
                .iter()
                .rev()
                .cloned()
                .collect::<String>()
        } else {
            self.text_graphemes[cursor..].concat()
        };
        let mut count = 0;
        for segment in text.split_word_bounds() {
            count += segment.graphemes(true).count();
            if !segment.chars().all(char::is_whitespace) {
                break;
            }
        }
        if backwards {
            cursor.saturating_sub(count)
        } else {
            cursor + count
        }
    }

    pub(super) fn move_horizontal(&mut self, backwards: bool, word: bool, extend: bool) {
        // 普通方向键先收拢选区，不能从活动端额外跨过一个字符。
        if !extend
            && !word
            && let Some((start, end)) = self.selection_range
        {
            self.set_cursor(if backwards { start } else { end }, false);
            return;
        }
        let next = if word {
            self.word_boundary(backwards)
        } else if backwards {
            self.cursor_position.saturating_sub(1)
        } else {
            self.cursor_position + 1
        };
        self.set_cursor(next, extend);
    }

    pub(super) fn delete_word(&mut self, backwards: bool) {
        if self.delete_selection() {
            return;
        }
        let next = self.word_boundary(backwards);
        let start = next.min(self.cursor_position);
        let end = next.max(self.cursor_position);
        self.text_graphemes.drain(start..end);
        self.set_cursor(start, false);
        self.sync_value();
    }
}
