//! Badge feedback component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const COUNT_HEIGHT: f32 = 20.0;
const COUNT_MIN_WIDTH: f32 = 20.0;
const DOT_SIZE: f32 = 8.0;
const STATUS_DOT_SIZE: f32 = 8.0;
const STATUS_TEXT_GAP: f32 = 8.0;

#[derive(Debug, Clone)]
pub struct BadgeConfig {
    pub count: u32,
    pub show_zero: bool,
    pub dot: bool,
    pub status: Option<BadgeStatus>,
    pub text: Option<String>,
    pub overflow_count: u32,
    pub color: Option<[f32; 4]>,
}

impl Default for BadgeConfig {
    fn default() -> Self {
        Self {
            count: 0,
            show_zero: false,
            dot: false,
            status: None,
            text: None,
            overflow_count: 99,
            color: None,
        }
    }
}

impl BadgeConfig {
    pub fn new(count: u32) -> Self {
        Self {
            count,
            ..Self::default()
        }
    }

    pub fn show_zero(mut self, show_zero: bool) -> Self {
        self.show_zero = show_zero;
        self
    }

    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    pub fn status(mut self, status: BadgeStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn overflow_count(mut self, overflow_count: u32) -> Self {
        self.overflow_count = overflow_count;
        self
    }

    pub fn color(mut self, color: [f32; 4]) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BadgeStatus {
    Success,
    Processing,
    Default,
    Error,
    Warning,
}

#[derive(Debug, Clone)]
pub struct Badge {
    pub config: BadgeConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    custom_size: Option<(f32, f32)>,
}

impl Default for Badge {
    fn default() -> Self {
        Self::new(BadgeConfig::default())
    }
}

impl Badge {
    pub fn new(config: BadgeConfig) -> Self {
        let mut badge = Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (COUNT_MIN_WIDTH, COUNT_HEIGHT),
            custom_size: None,
        };
        badge.update_size();
        badge
    }

    pub fn count(count: u32) -> Self {
        Self::new(BadgeConfig::new(count))
    }

    pub fn dot() -> Self {
        Self::new(BadgeConfig::default().dot(true))
    }

    pub fn status(status: BadgeStatus, text: impl Into<String>) -> Self {
        Self::new(BadgeConfig::default().status(status).text(text))
    }

    pub fn show_zero(mut self, show_zero: bool) -> Self {
        self.config.show_zero = show_zero;
        self.update_size();
        self
    }

    pub fn overflow_count(mut self, overflow_count: u32) -> Self {
        self.config.overflow_count = overflow_count;
        self.update_size();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.config.text = Some(text.into());
        self.update_size();
        self
    }

    pub fn color(mut self, color: [f32; 4]) -> Self {
        self.config.color = Some(color);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.custom_size = Some((width, height));
        self.update_size();
        self
    }

    pub fn display_text(&self) -> Option<String> {
        if self.config.status.is_some() || self.config.dot {
            return self.config.text.clone();
        }
        if self.config.count == 0 && !self.config.show_zero {
            return None;
        }
        Some(if self.config.count > self.config.overflow_count {
            format!("{}+", self.config.overflow_count)
        } else {
            self.config.count.to_string()
        })
    }

    fn update_size(&mut self) {
        let natural_size = if self.config.status.is_some() {
            let text_width = self
                .config
                .text
                .as_ref()
                .map(|text| text.chars().count() as f32 * 7.0)
                .unwrap_or(0.0);
            (
                STATUS_DOT_SIZE
                    + if text_width > 0.0 {
                        STATUS_TEXT_GAP + text_width
                    } else {
                        0.0
                    },
                COUNT_HEIGHT,
            )
        } else if self.config.dot {
            (DOT_SIZE, DOT_SIZE)
        } else if let Some(text) = self.display_text() {
            let width = (text.chars().count() as f32 * 7.0 + 12.0).max(COUNT_MIN_WIDTH);
            (width, COUNT_HEIGHT)
        } else {
            (0.0, 0.0)
        };
        self.size = self.custom_size.unwrap_or(natural_size);
    }

    fn status_color(&self, status: BadgeStatus) -> [f32; 4] {
        let theme = current_theme();
        match status {
            BadgeStatus::Success => theme.colors.success,
            BadgeStatus::Processing => theme.colors.primary,
            BadgeStatus::Default => theme.colors.text_quaternary,
            BadgeStatus::Error => theme.colors.error,
            BadgeStatus::Warning => theme.colors.warning,
        }
    }

    fn badge_color(&self) -> [f32; 4] {
        self.config
            .color
            .unwrap_or_else(|| current_theme().colors.error)
    }

    fn render_status(&self, ctx: &mut UIRenderContext, status: BadgeStatus) {
        let theme = current_theme();
        let dot_y = (self.size.1 - STATUS_DOT_SIZE) / 2.0;
        let color = self.config.color.unwrap_or(self.status_color(status));
        ctx.fill_rounded_rect(
            Rect::new(0.0, dot_y, STATUS_DOT_SIZE, STATUS_DOT_SIZE),
            STATUS_DOT_SIZE,
            STATUS_DOT_SIZE,
            STATUS_DOT_SIZE / 2.0,
            color,
        );
        if status == BadgeStatus::Processing {
            ctx.stroke_rounded_rect(
                Rect::new(
                    -2.0,
                    dot_y - 2.0,
                    STATUS_DOT_SIZE + 4.0,
                    STATUS_DOT_SIZE + 4.0,
                ),
                (STATUS_DOT_SIZE + 4.0) / 2.0,
                1.0,
                [color[0], color[1], color[2], 0.28],
                None,
            );
        }

        if let Some(text) = &self.config.text {
            ctx.draw_text(
                text,
                Point::new(STATUS_DOT_SIZE + STATUS_TEXT_GAP, self.size.1 / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                theme.colors.text_primary,
                13.0,
            );
        }
    }

    fn render_count(&self, ctx: &mut UIRenderContext, text: &str) {
        let width = self.size.0.max(COUNT_MIN_WIDTH);
        ctx.fill_rounded_rect(
            Rect::new(0.0, 0.0, width, COUNT_HEIGHT),
            width,
            COUNT_HEIGHT,
            COUNT_HEIGHT / 2.0,
            self.badge_color(),
        );
        ctx.draw_text(
            text,
            Point::new(width / 2.0, COUNT_HEIGHT / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            [1.0, 1.0, 1.0, 1.0],
            11.0,
        );
    }
}

#[derive(Debug, Clone)]
pub struct BadgeRibbon {
    pub text: String,
    pub color: Option<String>,
}

#[cfg(test)]
mod tests;

#[path = "badge/component_contract.rs"]
mod component_contract;
