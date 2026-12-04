//! Typography 组件
//!
//! Ant Design Typography 组件，包括 Title, Paragraph, Text, Link

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{PointerPhase, UiEvent};
use crate::core::layout_props::LayoutProps;
use crate::core::renderer::{Point, Rect, UIRenderContext};
use crate::core::theme::current_theme;
use crate::core::{TextAlign, TextBaseline, Theme};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

// ============================================================================
// Typography Level (标题级别)
// ============================================================================

// ============================================================================
// Typography Type (文本类型)
// ============================================================================

/// 文本类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypographyType {
    /// 默认
    Default,
    /// 次要文本
    Secondary,
    /// 成功
    Success,
    /// 警告
    Warning,
    /// 危险
    Danger,
}

impl TypographyType {
    /// 获取颜色
    pub fn color(&self, theme: &Theme) -> [f32; 4] {
        match self {
            TypographyType::Default => theme.colors.text_primary,
            TypographyType::Secondary => theme.colors.text_secondary,
            TypographyType::Success => theme.colors.success,
            TypographyType::Warning => theme.colors.warning,
            TypographyType::Danger => theme.colors.error,
        }
    }
}

// ============================================================================
// Title 组件
// ============================================================================

// ============================================================================
// Paragraph 组件
// ============================================================================

// ============================================================================
// Link 组件
// ============================================================================

// ============================================================================
// Text 组件（基础文本）
// ============================================================================

#[path = "typography/title.rs"]
mod title;
pub use title::Title;
pub use title::TitleLevel;
#[path = "typography/paragraph.rs"]
mod paragraph;
pub use paragraph::Paragraph;
#[path = "typography/link.rs"]
mod link;
pub use link::Link;
#[path = "typography/text.rs"]
mod text;
pub use text::Text;
