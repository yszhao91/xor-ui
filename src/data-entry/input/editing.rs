//! 输入文本、光标与选择状态编辑。

use super::*;

impl Input {
    /// 未显式显示的密码统一遮盖字素，正文、选区、光标与 IME 测量使用同一呈现。
    pub(super) fn password_is_masked(&self) -> bool {
        self.config.input_type == InputType::Password && !self.password_visible
    }

    pub(super) fn display_slice(&self, start: usize, end: usize) -> String {
        if self.password_is_masked() {
            "*".repeat(end - start)
        } else {
            self.text_graphemes[start..end].concat()
        }
    }

    pub(super) fn cache_text_metrics(
        &mut self,
        ctx: &UIRenderContext,
        text_x: f32,
        font_size: f32,
    ) {
        self.cache_text_metrics_with(text_x, |prefix| ctx.measure_text(prefix, font_size));
    }

    /// 首次创建的无装饰内联输入尚未绘制，仍用默认渲染字体实际整形建立指针命中。
    /// 起点保留用户当前看到的正文左侧，不先按新光标滚动到字符串末尾。
    pub(crate) fn prepare_unadorned_pointer_metrics(
        &mut self,
    ) -> Result<(), crate::core::font::FontError> {
        let fonts = crate::core::font::FontSystem::shared()?;
        let font_size = self
            .config
            .style
            .and_then(|style| style.text.font_size)
            .unwrap_or_else(|| self.config.size.get_input_font_size());
        self.cache_text_metrics_with(self.text_padding_x().0, |prefix| {
            fonts.shape_text(prefix, font_size).width
        });
        Ok(())
    }

    pub(super) fn cache_text_metrics_with(
        &mut self,
        text_x: f32,
        mut measure: impl FnMut(&str) -> f32,
    ) {
        self.text_origin_x = text_x;
        self.grapheme_offsets.clear();
        self.grapheme_offsets.push(0.0);
        let mut prefix = String::new();
        for grapheme in &self.text_graphemes {
            if self.password_is_masked() {
                prefix.push('*');
            } else {
                prefix.push_str(grapheme);
            }
            self.grapheme_offsets.push(measure(&prefix));
        }
    }

    pub(super) fn cursor_index_at(&self, local_x: f32) -> usize {
        let target = (local_x - self.text_origin_x).max(0.0);
        self.grapheme_offsets
            .windows(2)
            .position(|pair| target < (pair[0] + pair[1]) * 0.5)
            .unwrap_or(self.text_graphemes.len())
    }

    pub(super) fn set_cursor_from_pointer(&mut self, local_x: f32, extend_selection: bool) {
        let next = self.cursor_index_at(local_x);
        if extend_selection {
            let anchor = self
                .pointer_selection_anchor
                .unwrap_or(self.cursor_position);
            self.cursor_position = next;
            self.selection_range = if anchor == next {
                None
            } else {
                Some((anchor.min(next), anchor.max(next)))
            };
        } else {
            self.cursor_position = next;
            self.clear_selection();
        }
    }

    pub(super) fn clear_selection(&mut self) {
        self.selection_range = None;
        self.selection_anchor = None;
    }

    pub(super) fn set_cursor(&mut self, position: usize, extend_selection: bool) {
        if self.has_ime_preedit() {
            self.textarea.dirty = true;
        }
        self.textarea.preferred_x = None;
        self.textarea.reveal_cursor = true;
        let next = position.min(self.text_graphemes.len());
        if extend_selection {
            let anchor = *self.selection_anchor.get_or_insert(self.cursor_position);
            self.selection_range = if anchor == next {
                None
            } else {
                Some((anchor.min(next), anchor.max(next)))
            };
        } else {
            self.clear_selection();
        }
        self.cursor_position = next;
    }

    /// 选中完整文本，供同一 crate 内的复合编辑器建立“输入即替换”事务。
    pub(crate) fn select_all(&mut self) {
        self.selection_anchor = Some(0);
        self.cursor_position = self.text_graphemes.len();
        self.selection_range =
            (!self.text_graphemes.is_empty()).then_some((0, self.text_graphemes.len()));
    }

    pub(super) fn delete_selection(&mut self) -> bool {
        let Some((start, end)) = self.selection_range.take() else {
            return false;
        };
        self.text_graphemes.drain(start..end);
        self.cursor_position = start;
        self.selection_anchor = None;
        self.sync_value();
        true
    }

    pub(super) fn insert_text(&mut self, text: &str) {
        if self.config.read_only {
            return;
        }
        self.delete_selection();
        // 单行输入粘贴多行时仍保持一行，不能让不可见换行污染搜索/属性值。
        let normalized;
        let text = if self.config.input_type == InputType::Textarea {
            text
        } else {
            normalized = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
            &normalized
        };
        let mut incoming = split_graphemes(text);
        if let Some(max) = self.config.max_length {
            incoming.truncate(max.saturating_sub(self.text_graphemes.len()));
        }
        let inserted = incoming.len();
        self.text_graphemes
            .splice(self.cursor_position..self.cursor_position, incoming);
        self.cursor_position += inserted;
        self.sync_value();
    }

    pub(super) fn sync_value(&mut self) {
        self.replace_content_value(self.text_graphemes.concat());
        self.textarea.invalidate();
    }
}
