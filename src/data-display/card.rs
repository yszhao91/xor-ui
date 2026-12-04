// data-display/card.rs
// Ant Design 风格卡片组件

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::{InteractionState, PointerPhase, UiEvent};
use crate::core::layout_props::LayoutProps;
use crate::core::renderer::{Point, Rect, UIRenderContext};
use crate::core::theme::current_theme;
use crate::core::theme::{TextAlign, TextBaseline};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

// ============================================================================
// 卡片尺寸
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CardSize {
    Small,
    #[default]
    Default,
}

impl CardSize {
    pub fn padding(&self) -> f32 {
        match self {
            CardSize::Small => 12.0,
            CardSize::Default => 24.0,
        }
    }

    pub fn title_font_size(&self) -> f32 {
        match self {
            CardSize::Small => 14.0,
            CardSize::Default => 16.0,
        }
    }
}

// ============================================================================
// 卡片配置
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardConfig {
    pub title: Option<String>,
    pub bordered: bool,
    pub hoverable: bool,
    pub size: CardSize,
    pub loading: bool,
}

impl Default for CardConfig {
    fn default() -> Self {
        Self {
            title: None,
            bordered: true,
            hoverable: false,
            size: CardSize::Default,
            loading: false,
        }
    }
}

// ============================================================================
// 卡片组件
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    pub config: CardConfig,
    #[serde(skip)]
    pub state: InteractionState,
    pub content: String,
    pub extra: Option<String>,

    // 新的层级坐标系统
    #[serde(default)]
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Card {
    pub fn new(config: CardConfig) -> Self {
        Self {
            config,
            state: InteractionState::Normal,
            content: String::new(),
            extra: None,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (300.0, 200.0),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.config.title = Some(title.into());
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.config.bordered = bordered;
        self
    }

    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.config.hoverable = hoverable;
        self
    }

    pub fn size(mut self, size: CardSize) -> Self {
        self.config.size = size;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.config.loading = loading;
        self
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self
    }

    pub fn extra(mut self, extra: impl Into<String>) -> Self {
        self.extra = Some(extra.into());
        self
    }

    pub fn set_bounds(&mut self, bounds: Rect) {
        self.transform.local_transform =
            crate::core::transform::Transform2D::translate(bounds.x, bounds.y);
        self.size = (bounds.width, bounds.height);
        self.transform.mark_dirty();
    }

    pub fn position(&mut self, x: f32, y: f32) -> &mut Self {
        self.transform.set_position(x, y);
        self
    }

    fn render_card_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let padding = self.config.size.padding();

        // 使用本地坐标 (0, 0)
        let x = 0.0;
        let y = 0.0;
        let bounds = Rect::new(x, y, self.size.0, self.size.1);

        // 计算背景颜色
        let bg_color = theme.colors.bg_container;

        // 绘制卡片背景
        ctx.fill_rounded_rect(bounds, self.size.0, self.size.1, 8.0, bg_color);

        // 绘制边框
        if self.config.bordered {
            ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);
        }

        let mut content_y = y + padding;

        // 绘制标题区域
        if let Some(title) = &self.config.title {
            let title_height = self.config.size.title_font_size() + padding;

            // 标题背景（如果有边框，标题区域有底部边框）
            if self.config.bordered {
                let title_bottom = content_y + title_height;
                // 绘制标题底部分割线
                ctx.fill_rounded_rect(
                    Rect::new(
                        x + padding,
                        title_bottom - 1.0,
                        self.size.0 - padding * 2.0,
                        1.0,
                    ),
                    self.size.0 - padding * 2.0,
                    1.0,
                    0.0,
                    theme.colors.border_secondary,
                );
            }

            // 绘制标题文字
            ctx.draw_text(
                title,
                Point::new(x + padding, content_y),
                TextAlign::Left,
                TextBaseline::Top,
                theme.colors.text_primary,
                self.config.size.title_font_size(),
            );

            // 绘制额外内容（右上角）
            if let Some(extra) = &self.extra {
                ctx.draw_text(
                    extra,
                    Point::new(x + self.size.0 - padding, content_y),
                    TextAlign::Right,
                    TextBaseline::Top,
                    theme.colors.primary,
                    14.0,
                );
            }

            content_y += title_height + padding;
        }

        // 绘制内容
        if !self.content.is_empty() {
            ctx.draw_text(
                &self.content,
                Point::new(x + padding, content_y),
                TextAlign::Left,
                TextBaseline::Top,
                theme.colors.text_secondary,
                14.0,
            );
        }

        // 绘制加载状态
        if self.config.loading {
            // 简单的加载指示器（可以后续改进）
            ctx.draw_text(
                "Loading...",
                Point::new(x + self.size.0 / 2.0, y + self.size.1 / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_tertiary,
                14.0,
            );
        }
    }

    fn handle_card_event(&mut self, event: &UiEvent) -> bool {
        if !self.config.hoverable {
            return false;
        }

        if event.is_pointer_event(PointerPhase::Move) {
            let Some(point) = self.transform.event_point_to_local(event) else {
                return false;
            };
            let bounds = Rect::new(0.0, 0.0, self.size.0, self.size.1);
            if bounds.contains(point) {
                if self.state != InteractionState::Hover {
                    self.state = InteractionState::Hover;
                    return true;
                }
            } else if self.state == InteractionState::Hover {
                self.state = InteractionState::Normal;
                return true;
            }
        }

        false
    }

    pub fn builder() -> CardBuilder {
        CardBuilder::new()
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new(CardConfig::default())
    }
}

// ============================================================================
// Component trait 实现
// ============================================================================

// ============================================================================
// Builder
// ============================================================================

// ============================================================================
// 其他卡片相关组件（暂时保留结构）
// ============================================================================

#[path = "card/builder.rs"]
mod builder;
pub use builder::CardActions;
pub use builder::CardBuilder;
pub use builder::CardGrid;
pub use builder::CardMeta;
pub use builder::CardTabList;

#[path = "card/component_contract.rs"]
mod component_contract;
