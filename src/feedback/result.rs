//! Result feedback component.

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;
use serde::{Deserialize, Serialize};

const DEFAULT_WIDTH: f32 = 420.0;
const DEFAULT_HEIGHT: f32 = 232.0;
const ICON_BACKDROP_SIZE: f32 = 72.0;
const ICON_SIZE: f32 = 48.0;

#[derive(Debug, Clone)]
pub struct ResultConfig {
    pub status: ResultStatus,
    pub title: String,
    pub sub_title: Option<String>,
}

impl Default for ResultConfig {
    fn default() -> Self {
        Self {
            status: ResultStatus::Info,
            title: String::new(),
            sub_title: None,
        }
    }
}

impl ResultConfig {
    pub fn new(status: ResultStatus, title: impl Into<String>) -> Self {
        Self {
            status,
            title: title.into(),
            sub_title: None,
        }
    }

    pub fn sub_title(mut self, sub_title: impl Into<String>) -> Self {
        self.sub_title = Some(sub_title.into());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResultStatus {
    Success,
    Error,
    Info,
    Warning,
    NotFound,
    Forbidden,
}

#[derive(Debug, Clone)]
pub struct Result {
    pub config: ResultConfig,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Default for Result {
    fn default() -> Self {
        Self::new(ResultConfig::default())
    }
}

impl Result {
    pub fn new(config: ResultConfig) -> Self {
        Self {
            config,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (DEFAULT_WIDTH, DEFAULT_HEIGHT),
        }
    }

    pub fn success(title: impl Into<String>) -> Self {
        Self::new(ResultConfig::new(ResultStatus::Success, title))
    }

    pub fn error(title: impl Into<String>) -> Self {
        Self::new(ResultConfig::new(ResultStatus::Error, title))
    }

    pub fn info(title: impl Into<String>) -> Self {
        Self::new(ResultConfig::new(ResultStatus::Info, title))
    }

    pub fn warning(title: impl Into<String>) -> Self {
        Self::new(ResultConfig::new(ResultStatus::Warning, title))
    }

    pub fn not_found(title: impl Into<String>) -> Self {
        Self::new(ResultConfig::new(ResultStatus::NotFound, title))
    }

    pub fn forbidden(title: impl Into<String>) -> Self {
        Self::new(ResultConfig::new(ResultStatus::Forbidden, title))
    }

    pub fn sub_title(mut self, sub_title: impl Into<String>) -> Self {
        self.config.sub_title = Some(sub_title.into());
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    fn display_title(&self) -> &str {
        if !self.config.title.is_empty() {
            return &self.config.title;
        }
        match self.config.status {
            ResultStatus::Success => "成功",
            ResultStatus::Error => "错误",
            ResultStatus::Info => "信息",
            ResultStatus::Warning => "警告",
            ResultStatus::NotFound => "未找到",
            ResultStatus::Forbidden => "无权限",
        }
    }

    fn status_icon(&self) -> Option<SemanticIcon> {
        match self.config.status {
            ResultStatus::Success => Some(SemanticIcon::Success),
            ResultStatus::Error => Some(SemanticIcon::Failure),
            ResultStatus::Info => Some(SemanticIcon::Info),
            ResultStatus::Warning => Some(SemanticIcon::Warning),
            ResultStatus::NotFound | ResultStatus::Forbidden => None,
        }
    }

    fn status_code(&self) -> Option<&'static str> {
        match self.config.status {
            ResultStatus::NotFound => Some("404"),
            ResultStatus::Forbidden => Some("403"),
            _ => None,
        }
    }

    fn colors(&self) -> ([f32; 4], [f32; 4]) {
        let theme = current_theme();
        match self.config.status {
            ResultStatus::Success => (theme.colors.success, theme.colors.success_bg),
            ResultStatus::Error => (theme.colors.error, theme.colors.error_bg),
            ResultStatus::Info => (theme.colors.info, theme.colors.info_bg),
            ResultStatus::Warning => (theme.colors.warning, theme.colors.warning_bg),
            ResultStatus::NotFound => (theme.colors.text_tertiary, theme.colors.bg_layout),
            ResultStatus::Forbidden => (theme.colors.warning, theme.colors.warning_bg),
        }
    }

    fn render_status_artwork(&self, ctx: &mut UIRenderContext, center_x: f32, top: f32) {
        let (color, bg) = self.colors();
        let icon_rect = Rect::new(
            center_x - ICON_BACKDROP_SIZE / 2.0,
            top,
            ICON_BACKDROP_SIZE,
            ICON_BACKDROP_SIZE,
        );
        ctx.fill_rounded_rect(
            icon_rect,
            icon_rect.width,
            icon_rect.height,
            ICON_BACKDROP_SIZE / 2.0,
            bg,
        );

        if let Some(icon) = self.status_icon() {
            let icon_pos = Point::new(
                center_x - ICON_SIZE / 2.0,
                top + (ICON_BACKDROP_SIZE - ICON_SIZE) / 2.0,
            );
            if !ctx.draw_semantic_icon(icon, icon_pos, ICON_SIZE, color) {
                self.render_fallback_mark(ctx, center_x, top + ICON_BACKDROP_SIZE / 2.0, color);
            }
            return;
        }

        if let Some(code) = self.status_code() {
            ctx.draw_text(
                code,
                Point::new(center_x, top + ICON_BACKDROP_SIZE / 2.0),
                TextAlign::Center,
                TextBaseline::Middle,
                color,
                26.0,
            );
        }
    }

    fn render_fallback_mark(
        &self,
        ctx: &mut UIRenderContext,
        center_x: f32,
        center_y: f32,
        color: [f32; 4],
    ) {
        ctx.fill_rounded_rect(
            Rect::new(center_x - 4.0, center_y - 16.0, 8.0, 22.0),
            8.0,
            22.0,
            4.0,
            color,
        );
        ctx.fill_rounded_rect(
            Rect::new(center_x - 4.0, center_y + 10.0, 8.0, 8.0),
            8.0,
            8.0,
            4.0,
            color,
        );
    }
}

impl Component for Result {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let bounds = self.local_bounds();
        let center_x = bounds.width / 2.0;
        let artwork_top = 28.0_f32.max(bounds.height * 0.14);

        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            8.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(bounds, 8.0, 1.0, theme.colors.border_secondary, None);

        self.render_status_artwork(ctx, center_x, artwork_top);

        let title_y = artwork_top + ICON_BACKDROP_SIZE + 32.0;
        ctx.draw_text(
            self.display_title(),
            Point::new(center_x, title_y),
            TextAlign::Center,
            TextBaseline::Middle,
            theme.colors.text_primary,
            18.0,
        );

        if let Some(sub_title) = &self.config.sub_title {
            ctx.draw_text(
                sub_title,
                Point::new(center_x, title_y + 30.0),
                TextAlign::Center,
                TextBaseline::Middle,
                theme.colors.text_secondary,
                13.0,
            );
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}

#[cfg(test)]
mod tests;
