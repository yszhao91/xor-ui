//! Tree 的视觉与交互配置。

use serde::{Deserialize, Serialize};

use crate::StyleProps;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeConfig {
    pub checkable: bool,
    pub selectable: bool,
    /// 是否允许通过 Ctrl/Command 与 Shift 维护多行选区。
    pub multiple: bool,
    pub show_line: bool,
    pub default_expand_all: bool,
    pub row_height: f32,
    pub indent: f32,
    pub style: StyleProps,
    pub row_style: StyleProps,
    pub hover_style: StyleProps,
    pub selected_style: StyleProps,
    pub text_style: StyleProps,
    pub disabled_text_style: StyleProps,
    pub line_style: StyleProps,
    pub switcher_style: StyleProps,
    pub checkbox_style: StyleProps,
    pub checkbox_checked_style: StyleProps,
    pub checkbox_mark_style: StyleProps,
}

impl Default for TreeConfig {
    fn default() -> Self {
        Self {
            checkable: false,
            selectable: true,
            multiple: false,
            show_line: false,
            default_expand_all: false,
            row_height: 28.0,
            indent: 20.0,
            style: StyleProps::new(),
            row_style: StyleProps::new(),
            hover_style: StyleProps::new(),
            selected_style: StyleProps::new(),
            text_style: StyleProps::new(),
            disabled_text_style: StyleProps::new(),
            line_style: StyleProps::new(),
            switcher_style: StyleProps::new(),
            checkbox_style: StyleProps::new(),
            checkbox_checked_style: StyleProps::new(),
            checkbox_mark_style: StyleProps::new(),
        }
    }
}

impl TreeConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn checkable(mut self, value: bool) -> Self {
        self.checkable = value;
        self
    }

    pub fn selectable(mut self, value: bool) -> Self {
        self.selectable = value;
        self
    }

    pub fn multiple(mut self, value: bool) -> Self {
        self.multiple = value;
        self
    }

    pub fn show_line(mut self, value: bool) -> Self {
        self.show_line = value;
        self
    }

    pub fn default_expand_all(mut self, value: bool) -> Self {
        self.default_expand_all = value;
        self
    }

    pub fn style(mut self, value: StyleProps) -> Self {
        self.style = value;
        self
    }

    pub fn row_style(mut self, value: StyleProps) -> Self {
        self.row_style = value;
        self
    }

    pub fn hover_style(mut self, value: StyleProps) -> Self {
        self.hover_style = value;
        self
    }

    pub fn selected_style(mut self, value: StyleProps) -> Self {
        self.selected_style = value;
        self
    }

    pub fn text_style(mut self, value: StyleProps) -> Self {
        self.text_style = value;
        self
    }

    pub fn disabled_text_style(mut self, value: StyleProps) -> Self {
        self.disabled_text_style = value;
        self
    }

    pub fn line_style(mut self, value: StyleProps) -> Self {
        self.line_style = value;
        self
    }

    pub fn switcher_style(mut self, value: StyleProps) -> Self {
        self.switcher_style = value;
        self
    }

    pub fn checkbox_style(mut self, value: StyleProps) -> Self {
        self.checkbox_style = value;
        self
    }

    pub fn checkbox_checked_style(mut self, value: StyleProps) -> Self {
        self.checkbox_checked_style = value;
        self
    }

    pub fn checkbox_mark_style(mut self, value: StyleProps) -> Self {
        self.checkbox_mark_style = value;
        self
    }
}
