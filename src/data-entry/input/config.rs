//! 原Input输入类型、校验及公开配置，保持序列化身份不变。
use super::*;
// ============================================================================
// 输入类型

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InputType {
    #[default]
    Text,
    Password,
    Number,
    Email,
    Tel,
    Url,
    Search,
    Textarea,
}

// ============================================================================
// 外观变体

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InputVariant {
    #[default]
    Outlined,
    Filled,
    Borderless,
    Underlined,
}

// ============================================================================
// 校验状态

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InputStatus {
    #[default]
    Normal,
    Warning,
    Error,
}

impl InputStatus {
    pub fn get_border_color(&self, theme: &Theme, state: &InputState) -> [f32; 4] {
        match (self, state) {
            (InputStatus::Error, _) => theme.colors.error,
            (InputStatus::Warning, _) => theme.colors.warning,
            (InputStatus::Normal, InputState::Focus) => theme.colors.primary,
            (InputStatus::Normal, InputState::Hover) => theme.colors.primary_hover,
            (InputStatus::Normal, _) => theme.colors.border,
        }
    }
}

// ============================================================================
// 交互状态

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InputState {
    #[default]
    Normal,
    Hover,
    Focus,
    Disabled,
}

// ============================================================================
// 自定义样式
// ============================================================================

pub type InputStyle = StyleProps;

// ============================================================================
// IME 组合状态

#[derive(Debug, Clone, Default)]
pub struct ImeState {
    /// 尚未提交到输入值的组合文本。
    pub preedit: Option<String>,
    /// 组合文本内的字素位置；None遵循平台约定隐藏光标。
    pub cursor: Option<usize>,
}

// ============================================================================
// 输入配置

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    pub id: String,
    pub input_type: InputType,
    pub size: Size,
    pub variant: InputVariant,
    pub value: String,
    pub placeholder: String,
    pub disabled: bool,
    /// 只读保留焦点、选择、复制和滚动，禁止文本修改；旧配置默认仍可编辑。
    #[serde(default)]
    pub read_only: bool,
    pub status: InputStatus,
    pub allow_clear: bool,
    pub show_count: bool,
    pub max_length: Option<usize>,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub prefix_icon: Option<crate::core::SemanticIcon>,
    pub suffix_icon: Option<crate::core::SemanticIcon>,
    pub style: Option<InputStyle>,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            input_type: InputType::Text,
            size: Size::Middle,
            variant: InputVariant::Outlined,
            value: String::new(),
            placeholder: String::new(),
            disabled: false,
            read_only: false,
            status: InputStatus::Normal,
            allow_clear: false,
            show_count: false,
            max_length: None,
            prefix: None,
            suffix: None,
            prefix_icon: None,
            suffix_icon: None,
            style: None,
        }
    }
}

impl InputConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn variant(mut self, variant: InputVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 创建可选择、复制的只读文本域，不使用禁用态代替只读态。
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn status(mut self, status: InputStatus) -> Self {
        self.status = status;
        self
    }

    pub fn allow_clear(mut self, allow_clear: bool) -> Self {
        self.allow_clear = allow_clear;
        self
    }

    pub fn show_count(mut self, show_count: bool) -> Self {
        self.show_count = show_count;
        self
    }

    pub fn max_length(mut self, max_length: usize) -> Self {
        self.max_length = Some(max_length);
        self
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn prefix_icon(mut self, icon: crate::core::SemanticIcon) -> Self {
        self.prefix_icon = Some(icon);
        self
    }

    pub fn suffix_icon(mut self, icon: crate::core::SemanticIcon) -> Self {
        self.suffix_icon = Some(icon);
        self
    }

    pub fn style(mut self, style: InputStyle) -> Self {
        self.style = Some(style);
        self
    }
}
