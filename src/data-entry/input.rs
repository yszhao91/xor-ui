//! xor-ui 输入控件。
//!
//! 文本编辑、绘制、平台交互与组合包装分别实现，主文件只保留公开模型和轻量装配。

mod click_selection;
mod composition;
#[cfg(test)]
#[path = "input/composition_tests.rs"]
mod composition_tests;
mod content;
mod context_menu;
mod editing;
mod history;
mod interaction;
mod keyboard;
mod navigation;
mod rendering;
mod textarea;
mod wrappers;

pub use wrappers::{InputGroup, InputNumber, InputPassword, InputSearch, InputWithAddOns};

#[cfg(test)]
#[path = "input/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "input/text_entry_tests.rs"]
mod text_entry_tests;

#[cfg(test)]
use crate::core::Point;
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{
    ClipboardEvent, ImeEvent, KeyCode, KeyboardEvent, KeyboardEventType, PointerPhase,
};
use crate::core::layout_props::LayoutProps;
use crate::core::style_props::StyleProps;
use crate::core::theme::{Size, TextAlign, TextBaseline, current_theme};
use crate::core::transform::Transform2D;
use crate::core::{Rect, SemanticIcon, Theme, UIRenderContext, UiEvent};
use crate::general::{StyledIcon, StyledSurface, StyledText};
use crate::impl_component_layout_props;
use composition::ime_cursor_grapheme_index;
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;

#[path = "input/config.rs"]
mod config;
#[cfg(test)]
#[path = "input/password_tests.rs"]
mod password_tests;
pub use config::*;

#[derive(Debug, Clone, Copy)]
struct ResolvedInputStyle {
    surface: StyleProps,
    placeholder_color: [f32; 4],
    affix_color: [f32; 4],
    focus_outline: StyleProps,
    focus_underline: StyleProps,
    cursor_style: StyleProps,
    clear_button_style: StyleProps,
    clear_icon_style: StyleProps,
    count_style: StyleProps,
}

// ============================================================================
// 输入组件

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Input {
    #[serde(skip, default = "Uuid::new_v4")]
    component_id: crate::core::ComponentId,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),

    pub config: InputConfig,
    /// 原内容写入的内部代次，仅供事件前后O(1)检测，不是文档授权修订。
    #[serde(skip)]
    content_generation: u64,
    pub state: InputState,
    pub hovered: bool,
    pub focused: bool,
    pub cursor_position: usize,
    #[serde(skip)]
    selection_range: Option<(usize, usize)>,
    #[serde(skip)]
    selection_anchor: Option<usize>,
    #[serde(skip)]
    pub ime_state: ImeState,
    #[serde(skip)]
    text_graphemes: Vec<String>,
    #[serde(skip)]
    text_origin_x: f32,
    #[serde(skip)]
    grapheme_offsets: Vec<f32>,
    #[serde(skip)]
    cursor_world_rect: Rect,
    #[serde(skip)]
    pointer_selection_anchor: Option<usize>,
    #[serde(skip)]
    click_selection: click_selection::ClickSelection,
    #[serde(skip)]
    textarea: textarea::TextAreaState,
    #[serde(skip)]
    history: history::TextHistory,
    #[serde(skip)]
    context_menu: Option<Box<crate::ContextMenu>>,
    /// 显式显隐仅影响呈现；Password 类型的复制和历史隔离始终保留。
    #[serde(skip)]
    password_visible: bool,
}

fn split_graphemes(text: &str) -> Vec<String> {
    UnicodeSegmentation::graphemes(text, true)
        .map(str::to_owned)
        .collect()
}

#[path = "input/api.rs"]
mod api;
#[path = "input/component.rs"]
mod component;
#[cfg(test)]
#[path = "input/editor_contract_tests.rs"]
mod editor_contract_tests;
#[cfg(test)]
#[path = "input/selection_runtime_tests.rs"]
mod selection_runtime_tests;
