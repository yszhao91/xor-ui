//! 从原正文与IME状态推导显示序列；预编辑不写入value、历史或第二份文档。
use super::*;

pub(super) struct InputDisplay<'a> {
    before: &'a [String],
    composing: Vec<&'a str>,
    after: &'a [String],
    source_end: usize,
    masked: bool,
    pub caret: usize,
    pub preedit: Option<(usize, usize)>,
}

impl InputDisplay<'_> {
    pub fn len(&self) -> usize {
        self.before.len() + self.composing.len() + self.after.len()
    }
    pub fn grapheme(&self, index: usize) -> &str {
        if self.masked {
            return "*";
        }
        if index < self.before.len() {
            &self.before[index]
        } else if index < self.before.len() + self.composing.len() {
            self.composing[index - self.before.len()]
        } else {
            &self.after[index - self.before.len() - self.composing.len()]
        }
    }
    pub fn slice(&self, start: usize, end: usize) -> String {
        (start..end).map(|index| self.grapheme(index)).collect()
    }
    /// 预编辑没有正文身份，命中组合区时返回原替换范围的起点。
    pub fn source_position(&self, index: usize) -> usize {
        if index <= self.before.len() {
            index
        } else if index < self.before.len() + self.composing.len() {
            self.before.len()
        } else {
            self.source_end + index - self.before.len() - self.composing.len()
        }
    }
}

impl Input {
    pub(super) fn text_display(&self) -> InputDisplay<'_> {
        let preedit = self
            .ime_state
            .preedit
            .as_deref()
            .filter(|text| !text.is_empty() && self.focused && !self.config.disabled);
        let (start, end) = if preedit.is_some() {
            self.selection_range
                .unwrap_or((self.cursor_position, self.cursor_position))
        } else {
            (self.text_graphemes.len(), self.text_graphemes.len())
        };
        let composing: Vec<_> = preedit
            .into_iter()
            .flat_map(|text| UnicodeSegmentation::graphemes(text, true))
            .collect();
        let caret = if preedit.is_some() {
            start
                + self
                    .ime_state
                    .cursor
                    .unwrap_or(composing.len())
                    .min(composing.len())
        } else {
            self.cursor_position
        };
        InputDisplay {
            before: &self.text_graphemes[..start],
            after: &self.text_graphemes[end..],
            preedit: preedit.map(|_| (start, start + composing.len())),
            composing,
            source_end: end,
            masked: self.password_is_masked(),
            caret,
        }
    }
    pub(super) fn caret_is_visible(&self) -> bool {
        // winit明确规定None隐藏组合光标；候选窗仍可锚定预编辑末尾。
        self.focused
            && !self.config.disabled
            && (!self.has_ime_preedit() || self.ime_state.cursor.is_some())
    }
    pub(super) fn caret_advance_with(&self, mut measure: impl FnMut(&str) -> f32) -> f32 {
        let display = self.text_display();
        if let Some((start, _)) = display.preedit {
            measure(&display.slice(0, start)) + measure(&display.slice(start, display.caret))
        } else {
            measure(&display.slice(0, display.caret))
        }
    }
}

/// 平台传入UTF-8字节位置，统一向前对齐完整字素边界，不能切开组合字符。
pub(super) fn ime_cursor_grapheme_index(text: &str, byte_index: usize) -> usize {
    UnicodeSegmentation::grapheme_indices(text, true)
        .take_while(|(start, grapheme)| start + grapheme.len() <= byte_index.min(text.len()))
        .count()
}
