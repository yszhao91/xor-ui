//! Select公开配置、选项与序列化身份。
use super::*;

impl Size {
    pub fn select_height(&self) -> f32 {
        match self {
            Size::Small => 24.0,
            Size::Middle => 32.0,
            Size::Large => 40.0,
        }
    }

    pub fn select_font_size(&self) -> f32 {
        match self {
            Size::Small => 14.0,
            Size::Middle => 14.0,
            Size::Large => 16.0,
        }
    }

    pub fn select_padding_x(&self) -> f32 {
        match self {
            Size::Small => 8.0,
            Size::Middle | Size::Large => 12.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectConfig {
    #[serde(skip)]
    pub options: Vec<SelectOption>,
    pub placeholder: String,
    pub disabled: bool,
    pub mode: SelectMode,
    pub size: Size,
    pub allow_clear: bool,
    pub show_search: bool,
}

impl Default for SelectConfig {
    fn default() -> Self {
        Self {
            options: Vec::new(),
            placeholder: "请选择".to_string(),
            disabled: false,
            mode: SelectMode::Single,
            size: Size::Middle,
            allow_clear: false,
            show_search: false,
        }
    }
}

impl SelectConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn options(mut self, options: Vec<SelectOption>) -> Self {
        self.options = options;
        self
    }

    pub fn mode(mut self, mode: SelectMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn allow_clear(mut self, allow_clear: bool) -> Self {
        self.allow_clear = allow_clear;
        self
    }

    pub fn show_search(mut self, show_search: bool) -> Self {
        self.show_search = show_search;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    /// 下拉候选的次级说明；选中控件仍只呈现主标题。
    #[serde(default)]
    pub description: Option<String>,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// 为候选增加第二行说明，不改变value或主标题。
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SelectMode {
    Single,
    Multiple,
    Tags,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SelectType {
    Default,
    Bordered,
    Borderless,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SelectState {
    #[default]
    Normal,
    Hover,
    Focus,
    Disabled,
}
