//! Skeleton loading placeholders.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{Size, current_theme};
use crate::core::{Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 320.0;
const DEFAULT_HEIGHT: f32 = 136.0;
const PADDING: f32 = 20.0;
const AVATAR_GAP: f32 = 16.0;
const TITLE_HEIGHT: f32 = 16.0;
const LINE_HEIGHT: f32 = 12.0;
const LINE_GAP: f32 = 14.0;

#[derive(Debug, Clone)]
pub struct SkeletonConfig {
    pub active: bool,
    pub avatar: bool,
    pub paragraph: bool,
    pub title: bool,
    pub paragraph_rows: usize,
}

impl Default for SkeletonConfig {
    fn default() -> Self {
        Self {
            active: false,
            avatar: false,
            paragraph: true,
            title: true,
            paragraph_rows: 3,
        }
    }
}

impl SkeletonConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn avatar(mut self, avatar: bool) -> Self {
        self.avatar = avatar;
        self
    }

    pub fn paragraph(mut self, paragraph: bool) -> Self {
        self.paragraph = paragraph;
        self
    }

    pub fn title(mut self, title: bool) -> Self {
        self.title = title;
        self
    }

    pub fn paragraph_rows(mut self, rows: usize) -> Self {
        self.paragraph_rows = rows.max(1);
        self
    }
}

#[derive(Debug, Clone)]
pub struct Skeleton {
    pub config: SkeletonConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new(SkeletonConfig::default())
    }
}

impl Skeleton {
    pub fn new(config: SkeletonConfig) -> Self {
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_WIDTH, DEFAULT_HEIGHT),
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.config.active = active;
        self
    }

    pub fn avatar(mut self, avatar: bool) -> Self {
        self.config.avatar = avatar;
        self
    }

    pub fn paragraph(mut self, paragraph: bool) -> Self {
        self.config.paragraph = paragraph;
        self
    }

    pub fn title(mut self, title: bool) -> Self {
        self.config.title = title;
        self
    }

    pub fn paragraph_rows(mut self, rows: usize) -> Self {
        self.config.paragraph_rows = rows.max(1);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    fn render_placeholder(&self, ctx: &mut UIRenderContext, rect: Rect, radius: f32) {
        draw_placeholder(ctx, rect, radius, self.config.active);
    }
}

fn skeleton_avatar_size(size: Size) -> f32 {
    match size {
        Size::Small => 24.0,
        Size::Middle => 32.0,
        Size::Large => 40.0,
    }
}

fn draw_placeholder(ctx: &mut UIRenderContext, rect: Rect, radius: f32, active: bool) {
    let theme = current_theme();
    ctx.fill_rounded_rect(
        rect,
        rect.width,
        rect.height,
        radius,
        theme.colors.component,
    );

    if active && rect.width >= 24.0 && rect.height >= 8.0 {
        let highlight_width = (rect.width * 0.28).clamp(16.0, 56.0);
        let highlight = Rect::new(
            rect.x + rect.width * 0.18,
            rect.y + 1.0,
            highlight_width,
            (rect.height - 2.0).max(1.0),
        );
        ctx.fill_rounded_rect(
            highlight,
            highlight.width,
            highlight.height,
            radius.min(highlight.height / 2.0),
            theme.colors.component_hover,
        );
    }
}

fn resolve_width(value: &str, container_width: f32) -> f32 {
    let trimmed = value.trim();
    if let Some(percent) = trimmed.strip_suffix('%') {
        return percent
            .trim()
            .parse::<f32>()
            .map(|value| container_width * (value / 100.0))
            .unwrap_or(container_width);
    }
    trimmed.parse::<f32>().unwrap_or(container_width)
}

#[cfg(test)]
mod tests;

#[path = "skeleton/avatar.rs"]
mod avatar;
pub use avatar::SkeletonAvatar;
pub use avatar::SkeletonAvatarShape;
#[path = "skeleton/button.rs"]
mod button;
pub use button::SkeletonButton;
pub use button::SkeletonButtonShape;
#[path = "skeleton/paragraph.rs"]
mod paragraph;
pub use paragraph::SkeletonParagraph;
#[path = "skeleton/image.rs"]
mod image;
pub use image::SkeletonImage;

#[path = "skeleton/component_contract.rs"]
mod component_contract;
