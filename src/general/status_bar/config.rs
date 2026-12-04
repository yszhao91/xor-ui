//! 状态栏配置、样式合并与尺寸规则。
use super::StatusBarItemTone;
use crate::core::style_props::{EdgeInsets, StyleProps};

#[derive(Debug, Clone)]
pub struct StatusBarConfig {
    pub height: f32,
    pub padding_x: f32,
    pub gap: f32,
    pub item_padding_x: f32,
    pub text_size: f32,
    pub icon_size: f32,
    pub show_surface: bool,
    pub style: StyleProps,
    pub item_style: StyleProps,
    pub text_style: StyleProps,
    pub icon_style: StyleProps,
    pub separator_style: StyleProps,
    pub border_style: StyleProps,
    pub hover_style: StyleProps,
    pub active_style: StyleProps,
    pub muted_text_style: StyleProps,
    pub accent_text_style: StyleProps,
    pub success_text_style: StyleProps,
    pub warning_text_style: StyleProps,
    pub error_text_style: StyleProps,
    pub background_color: [f32; 4],
    pub border_color: [f32; 4],
    pub separator_color: [f32; 4],
    pub hover_color: [f32; 4],
    pub active_color: [f32; 4],
    pub text_color: [f32; 4],
    pub muted_text_color: [f32; 4],
    pub accent_text_color: [f32; 4],
    pub success_text_color: [f32; 4],
    pub warning_text_color: [f32; 4],
    pub error_text_color: [f32; 4],
}

impl Default for StatusBarConfig {
    fn default() -> Self {
        Self {
            height: 28.0,
            padding_x: 12.0,
            gap: 14.0,
            item_padding_x: 6.0,
            text_size: 12.0,
            icon_size: 12.0,
            show_surface: true,
            style: StyleProps::new(),
            item_style: StyleProps::new(),
            text_style: StyleProps::new(),
            icon_style: StyleProps::new(),
            separator_style: StyleProps::new(),
            border_style: StyleProps::new(),
            hover_style: StyleProps::new(),
            active_style: StyleProps::new(),
            muted_text_style: StyleProps::new(),
            accent_text_style: StyleProps::new(),
            success_text_style: StyleProps::new(),
            warning_text_style: StyleProps::new(),
            error_text_style: StyleProps::new(),
            background_color: [0.08, 0.09, 0.11, 1.0],
            border_color: [1.0, 1.0, 1.0, 0.10],
            separator_color: [1.0, 1.0, 1.0, 0.14],
            hover_color: [1.0, 1.0, 1.0, 0.08],
            active_color: [1.0, 1.0, 1.0, 0.12],
            text_color: [1.0, 1.0, 1.0, 0.72],
            muted_text_color: [1.0, 1.0, 1.0, 0.50],
            accent_text_color: [0.54, 0.74, 1.0, 1.0],
            success_text_color: [0.52, 0.86, 0.48, 1.0],
            warning_text_color: [1.0, 0.76, 0.32, 1.0],
            error_text_color: [1.0, 0.45, 0.45, 1.0],
        }
    }
}

impl StatusBarConfig {
    pub fn style(mut self, style: StyleProps) -> Self {
        self.style = self.style.merge(style);
        self
    }

    pub fn item_style(mut self, style: StyleProps) -> Self {
        self.item_style = self.item_style.merge(style);
        self
    }

    pub fn text_style(mut self, style: StyleProps) -> Self {
        self.text_style = self.text_style.merge(style);
        self
    }

    pub fn icon_style(mut self, style: StyleProps) -> Self {
        self.icon_style = self.icon_style.merge(style);
        self
    }

    pub fn separator_style(mut self, style: StyleProps) -> Self {
        self.separator_style = self.separator_style.merge(style);
        self
    }

    pub fn border_style(mut self, style: StyleProps) -> Self {
        self.border_style = self.border_style.merge(style);
        self
    }

    pub fn hover_style(mut self, style: StyleProps) -> Self {
        self.hover_style = self.hover_style.merge(style);
        self
    }

    pub fn active_style(mut self, style: StyleProps) -> Self {
        self.active_style = self.active_style.merge(style);
        self
    }

    pub fn muted_text_style(mut self, style: StyleProps) -> Self {
        self.muted_text_style = self.muted_text_style.merge(style);
        self
    }

    pub fn accent_text_style(mut self, style: StyleProps) -> Self {
        self.accent_text_style = self.accent_text_style.merge(style);
        self
    }

    pub fn success_text_style(mut self, style: StyleProps) -> Self {
        self.success_text_style = self.success_text_style.merge(style);
        self
    }

    pub fn warning_text_style(mut self, style: StyleProps) -> Self {
        self.warning_text_style = self.warning_text_style.merge(style);
        self
    }

    pub fn error_text_style(mut self, style: StyleProps) -> Self {
        self.error_text_style = self.error_text_style.merge(style);
        self
    }

    pub(super) fn resolved_height(&self) -> f32 {
        self.style.height.unwrap_or(self.height).max(1.0)
    }

    pub(super) fn resolved_width(&self, fallback: f32) -> f32 {
        self.style.width.unwrap_or(fallback).max(1.0)
    }

    pub(super) fn padding_left(&self) -> f32 {
        self.style
            .padding
            .map(|padding| padding.left)
            .unwrap_or(self.padding_x)
            .max(0.0)
    }

    pub(super) fn padding_right(&self) -> f32 {
        self.style
            .padding
            .map(|padding| padding.right)
            .unwrap_or(self.padding_x)
            .max(0.0)
    }

    pub(super) fn item_padding(&self) -> EdgeInsets {
        self.item_style
            .padding
            .unwrap_or_else(|| EdgeInsets::vertical_horizontal(0.0, self.item_padding_x))
    }

    pub(super) fn icon_size(&self) -> f32 {
        self.icon_style
            .width
            .or(self.icon_style.height)
            .unwrap_or(self.icon_size)
            .max(1.0)
    }

    pub(super) fn text_style_for_tone(&self, tone: StatusBarItemTone) -> StyleProps {
        let tone_color = match tone {
            StatusBarItemTone::Normal => self.text_color,
            StatusBarItemTone::Muted => self.muted_text_color,
            StatusBarItemTone::Accent => self.accent_text_color,
            StatusBarItemTone::Success => self.success_text_color,
            StatusBarItemTone::Warning => self.warning_text_color,
            StatusBarItemTone::Error => self.error_text_color,
        };
        let tone_style = match tone {
            StatusBarItemTone::Normal => StyleProps::new(),
            StatusBarItemTone::Muted => self.muted_text_style,
            StatusBarItemTone::Accent => self.accent_text_style,
            StatusBarItemTone::Success => self.success_text_style,
            StatusBarItemTone::Warning => self.warning_text_style,
            StatusBarItemTone::Error => self.error_text_style,
        };

        StyleProps::new()
            .color(tone_color)
            .font_size(self.text_size)
            .merge(self.text_style)
            .merge(tone_style)
    }
}
