//! 状态栏唯一模型与现有公开构造器。
use super::{StatusBarConfig, StatusBarItem};
use crate::core::{ComponentTransform, FontSystem, LayoutProps, StyleProps};
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct StatusBar {
    pub config: StatusBarConfig,
    pub items: Vec<StatusBarItem>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub(super) fonts: Option<Rc<FontSystem>>,
    pub(super) hovered_key: Option<String>,
    pub(super) pressed_key: Option<String>,
    pub(super) clicked_key: Option<String>,
}

impl StatusBar {
    pub fn new(items: Vec<StatusBarItem>) -> Self {
        Self::with_config(items, StatusBarConfig::default())
    }

    pub fn with_config(items: Vec<StatusBarItem>, config: StatusBarConfig) -> Self {
        let width = config.resolved_width(320.0);
        let height = config.resolved_height();
        Self {
            size: (width, height),
            config,
            items,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            fonts: FontSystem::shared().ok(),
            hovered_key: None,
            pressed_key: None,
            clicked_key: None,
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(1.0), height.max(1.0));
        self.config.height = height.max(1.0);
        self.config.style = self.config.style.size(self.size.0, self.size.1);
        self
    }

    pub fn show_surface(mut self, show: bool) -> Self {
        self.config.show_surface = show;
        self
    }

    pub fn style(mut self, style: StyleProps) -> Self {
        self.config.style = self.config.style.merge(style);
        self.size = (
            self.config.resolved_width(self.size.0),
            self.config.resolved_height(),
        );
        self
    }

    pub fn item_style(mut self, style: StyleProps) -> Self {
        self.config.item_style = self.config.item_style.merge(style);
        self
    }

    pub fn text_style(mut self, style: StyleProps) -> Self {
        self.config.text_style = self.config.text_style.merge(style);
        self
    }

    pub fn icon_style(mut self, style: StyleProps) -> Self {
        self.config.icon_style = self.config.icon_style.merge(style);
        self
    }

    pub fn separator_style(mut self, style: StyleProps) -> Self {
        self.config.separator_style = self.config.separator_style.merge(style);
        self
    }

    pub fn border_style(mut self, style: StyleProps) -> Self {
        self.config.border_style = self.config.border_style.merge(style);
        self
    }

    pub fn hover_style(mut self, style: StyleProps) -> Self {
        self.config.hover_style = self.config.hover_style.merge(style);
        self
    }

    pub fn active_style(mut self, style: StyleProps) -> Self {
        self.config.active_style = self.config.active_style.merge(style);
        self
    }

    pub fn muted_text_style(mut self, style: StyleProps) -> Self {
        self.config.muted_text_style = self.config.muted_text_style.merge(style);
        self
    }

    pub fn accent_text_style(mut self, style: StyleProps) -> Self {
        self.config.accent_text_style = self.config.accent_text_style.merge(style);
        self
    }

    pub fn success_text_style(mut self, style: StyleProps) -> Self {
        self.config.success_text_style = self.config.success_text_style.merge(style);
        self
    }

    pub fn warning_text_style(mut self, style: StyleProps) -> Self {
        self.config.warning_text_style = self.config.warning_text_style.merge(style);
        self
    }

    pub fn error_text_style(mut self, style: StyleProps) -> Self {
        self.config.error_text_style = self.config.error_text_style.merge(style);
        self
    }

    pub fn clicked_key(&self) -> Option<&str> {
        self.clicked_key.as_deref()
    }

    pub fn take_clicked_key(&mut self) -> Option<String> {
        self.clicked_key.take()
    }

    pub fn hovered_key(&self) -> Option<&str> {
        self.hovered_key.as_deref()
    }
}
