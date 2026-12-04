// data-entry/switch.rs
// Ant Design 风格开关组件 - 简化版

use crate::core::SemanticIcon;
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{InteractionState, PointerPhase, UiEvent};
use crate::core::layout_props::LayoutProps;
use crate::core::renderer::{Point, Rect, UIRenderContext};
use crate::core::theme::{Size, current_theme};
use crate::core::theme::{TextAlign, TextBaseline};
use crate::core::transform::Transform2D;
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// 开关配置
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchConfig {
    pub checked: bool,
    pub disabled: bool,
    pub loading: bool,
    pub size: Size,
    pub checked_children: Option<String>,
    pub unchecked_children: Option<String>,
    pub checked_icon: Option<SemanticIcon>,
    pub unchecked_icon: Option<SemanticIcon>,
}

impl Default for SwitchConfig {
    fn default() -> Self {
        Self {
            checked: false,
            disabled: false,
            loading: false,
            size: Size::Middle,
            checked_children: None,
            unchecked_children: None,
            checked_icon: None,
            unchecked_icon: None,
        }
    }
}

// ============================================================================
// 开关组件
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Switch {
    pub config: SwitchConfig,
    #[serde(skip)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    #[serde(skip)]
    pub state: InteractionState,
    pub animation_progress: f32,
    /// 仅记录原 Runtime 上次传入的时间，不创建时钟或计时器。
    #[serde(skip)]
    animation_last_tick: Option<web_time::Instant>,
    #[serde(skip, default = "Uuid::new_v4")]
    component_id: crate::core::ComponentId,
}

impl Switch {
    pub fn new(config: SwitchConfig) -> Self {
        let (width, height) = Self::compute_size(&config);
        let animation_progress = if config.checked { 1.0 } else { 0.0 };

        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            state: InteractionState::Normal,
            animation_progress,
            animation_last_tick: None,
            component_id: Uuid::new_v4(),
        }
    }

    fn approximate_text_width(text: &str, font_size: f32) -> f32 {
        text.chars()
            .map(|ch| {
                if ch.is_ascii() {
                    font_size * 0.55
                } else {
                    font_size
                }
            })
            .sum()
    }

    fn content_width(config: &SwitchConfig) -> f32 {
        let font_size = match config.size {
            Size::Small => 10.0,
            Size::Middle => 12.0,
            Size::Large => 13.0,
        };
        let icon_size = (config.size.switch_track_height() - 8.0).max(8.0);
        let text_width = config
            .checked_children
            .iter()
            .chain(config.unchecked_children.iter())
            .map(|text| Self::approximate_text_width(text, font_size))
            .fold(0.0, f32::max);
        let semantic_icon_width =
            if config.checked_icon.is_some() || config.unchecked_icon.is_some() {
                icon_size
            } else {
                0.0
            };
        text_width.max(semantic_icon_width)
    }

    fn compute_size(config: &SwitchConfig) -> (f32, f32) {
        let base_width = config.size.switch_track_width();
        let height = config.size.switch_track_height();
        let handle_size = config.size.switch_handle_size();
        let padding = config.size.switch_padding();
        let content_width = Self::content_width(config);
        let width = if content_width > 0.0 {
            base_width.max(handle_size + content_width + padding * 4.0 + 10.0)
        } else {
            base_width
        };
        (width, height)
    }

    fn refresh_size(&mut self) {
        self.size = Self::compute_size(&self.config);
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.local_transform = Transform2D::translate(x, y);
        self.transform.mark_dirty();
        self
    }

    pub fn id(&self) -> crate::core::ComponentId {
        self.component_id
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.config.checked = checked;
        self.animation_progress = if checked { 1.0 } else { 0.0 };
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.config.loading = loading;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.config.size = size;
        self.refresh_size();
        self
    }

    pub fn checked_children(mut self, text: impl Into<String>) -> Self {
        self.config.checked_children = Some(text.into());
        self.refresh_size();
        self
    }

    pub fn unchecked_children(mut self, text: impl Into<String>) -> Self {
        self.config.unchecked_children = Some(text.into());
        self.refresh_size();
        self
    }

    pub fn checked_icon(mut self, icon: SemanticIcon) -> Self {
        self.config.checked_icon = Some(icon);
        self.refresh_size();
        self
    }

    pub fn unchecked_icon(mut self, icon: SemanticIcon) -> Self {
        self.config.unchecked_icon = Some(icon);
        self.refresh_size();
        self
    }

    pub fn toggle(&mut self) {
        if !self.config.disabled && !self.config.loading {
            self.config.checked = !self.config.checked;
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        let target = if self.config.checked { 1.0 } else { 0.0 };
        let speed = 8.0;

        if self.animation_progress < target {
            self.animation_progress = (self.animation_progress + speed * delta_time).min(target);
        } else if self.animation_progress > target {
            self.animation_progress = (self.animation_progress - speed * delta_time).max(target);
        }
    }

    pub fn builder() -> SwitchBuilder {
        SwitchBuilder::new()
    }
}

impl Default for Switch {
    fn default() -> Self {
        Self::new(SwitchConfig::default())
    }
}

// ============================================================================
// Builder
// ============================================================================

#[cfg(test)]
mod tests;

#[path = "switch/builder.rs"]
mod builder;
pub use builder::SwitchBuilder;

#[path = "switch/interaction.rs"]
mod interaction;
#[path = "switch/painting.rs"]
mod painting;

#[path = "switch/animation.rs"]
mod animation;
#[cfg(test)]
#[path = "switch/animation_tests.rs"]
mod animation_tests;
#[path = "switch/component.rs"]
mod component;
