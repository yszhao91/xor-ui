//! 资源卡片的视觉呈现。

use super::*;

impl AssetItemView {
    pub(super) fn card_style(&self) -> StyleProps {
        let theme = current_theme();
        let state_style = if self.config.selected {
            StyleProps::new()
                .background(theme.colors.primary_bg)
                .border_color(theme.colors.primary)
                .border_width(1.0)
        } else if self.pressed {
            StyleProps::new().background(theme.colors.component_active)
        } else if self.hovered {
            StyleProps::new()
                .background(theme.colors.component_hover)
                .border_color(theme.colors.border_secondary)
        } else {
            StyleProps::new()
        };
        let custom_state_style = if self.config.selected {
            self.config.selected_style
        } else if self.pressed {
            self.config.pressed_style
        } else if self.hovered {
            self.config.hover_style
        } else {
            StyleProps::new()
        };
        StyleProps::new()
            .size(self.size.0, self.size.1)
            .background(theme.colors.bg_elevated)
            .border_radius(6.0)
            .border_width(1.0)
            .border_color(theme.colors.border_secondary)
            .color(theme.colors.text_primary)
            .font_size(13.0)
            .merge(self.config.style)
            .merge(state_style)
            .merge(custom_state_style)
            .size(self.size.0, self.size.1)
    }

    fn resolved_preview_style(&self, rect: Rect, compact: bool) -> StyleProps {
        let accent = self.config.item.asset_type.color();
        let base = StyleProps::new()
            .size(rect.width, rect.height)
            .background([
                accent[0],
                accent[1],
                accent[2],
                if compact { 0.13 } else { 0.12 },
            ])
            .border_radius(5.0)
            .border_color([accent[0], accent[1], accent[2], 0.34])
            .border_width(if compact { 0.0 } else { 1.0 });
        // 离屏模型和材质球有不透明留边。延续实际底色，宽卡片两侧不再叠加类型色。
        let base = if matches!(
            self.config.item.asset_type,
            crate::AssetType::Model | crate::AssetType::Material
        ) && let Some(image) = &self.config.item.preview
            && let Some([r, g, b, 255]) = image.rgba8.get(..4)
        {
            base.background([*r as f32 / 255., *g as f32 / 255., *b as f32 / 255., 1.])
                .border_width(0.)
        } else {
            base
        };
        let style = if compact {
            base.merge(self.config.preview_style)
                .merge(self.config.compact_preview_style)
        } else {
            base.merge(self.config.preview_style)
        };
        style.size(rect.width, rect.height)
    }

    fn text_style(
        default_color: [f32; 4],
        default_font_size: f32,
        style: StyleProps,
    ) -> StyleProps {
        StyleProps::new()
            .color(default_color)
            .font_size(default_font_size)
            .merge(style)
    }

    fn metadata_label(&self) -> String {
        self.config
            .item
            .metadata
            .get("detail")
            .filter(|detail| !detail.is_empty())
            .cloned()
            .unwrap_or_else(|| {
                format!(
                    "{} - {}",
                    self.config.item.asset_type.display_name(),
                    self.config.item.size_display()
                )
            })
    }

    pub(super) fn render_grid(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let width = self.size.0;
        let height = self.size.1;
        let padding = 8.0;
        let preview_h = (height * 0.52).clamp(44.0, 72.0);
        let preview = Rect::new(padding, padding, width - padding * 2.0, preview_h);
        let mut preview_surface =
            StyledSurface::from_rect(preview).style(self.resolved_preview_style(preview, false));
        Component::render(&mut preview_surface, ctx);
        self.render_preview(ctx, preview);
        let name_style = Self::text_style(theme.colors.text_primary, 13.0, self.config.name_style);
        let name_font = name_style.text.font_size.unwrap_or(13.0);
        let name = crate::core::text_fit::fit_text(
            ctx,
            &self.config.item.name,
            width - padding * 2.0,
            name_font,
        );
        let mut name_text = StyledText::new(&name)
            .position(padding, padding + preview_h + 18.0)
            .align(TextAlign::Left)
            .baseline(TextBaseline::Middle)
            .style(name_style);
        Component::render(&mut name_text, ctx);
        if self.config.show_metadata {
            // 预览卡片只显示类型与真实状态，完整导入细节保留在原条目元数据。
            let meta = if let Some(status) = self.config.item.metadata.get("status") {
                format!("{} · {status}", self.config.item.asset_type.display_name())
            } else {
                self.metadata_label()
            };
            let meta_style =
                Self::text_style(theme.colors.text_tertiary, 11.0, self.config.metadata_style);
            let meta_font = meta_style.text.font_size.unwrap_or(11.0);
            let meta =
                crate::core::text_fit::fit_text(ctx, &meta, width - padding * 2.0, meta_font);
            let mut meta_text = StyledText::new(&meta)
                .position(padding, height - 16.0)
                .align(TextAlign::Left)
                .baseline(TextBaseline::Middle)
                .style(meta_style);
            Component::render(&mut meta_text, ctx);
        }
    }

    pub(super) fn render_compact(&self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let width = self.size.0;
        let height = self.size.1;
        let padding = 8.0;
        let icon = Rect::new(padding, (height - 34.0) / 2.0, 34.0, 34.0);
        let mut icon_surface =
            StyledSurface::from_rect(icon).style(self.resolved_preview_style(icon, true));
        Component::render(&mut icon_surface, ctx);
        self.render_preview(ctx, icon);
        let text_x = icon.x + icon.width + 10.0;
        let name_style = Self::text_style(theme.colors.text_primary, 13.0, self.config.name_style);
        let name_font = name_style.text.font_size.unwrap_or(13.0);
        let name = crate::core::text_fit::fit_text(
            ctx,
            &self.config.item.name,
            width - text_x - padding,
            name_font,
        );
        let mut name_text = StyledText::new(&name)
            .position(text_x, height / 2.0 - 8.0)
            .align(TextAlign::Left)
            .baseline(TextBaseline::Middle)
            .style(name_style);
        Component::render(&mut name_text, ctx);
        if self.config.show_metadata {
            let meta = self.metadata_label();
            let meta_style =
                Self::text_style(theme.colors.text_tertiary, 11.0, self.config.metadata_style);
            let meta_font = meta_style.text.font_size.unwrap_or(11.0);
            let meta =
                crate::core::text_fit::fit_text(ctx, &meta, width - text_x - padding, meta_font);
            let mut meta_text = StyledText::new(&meta)
                .position(text_x, height / 2.0 + 10.0)
                .align(TextAlign::Left)
                .baseline(TextBaseline::Middle)
                .style(meta_style);
            Component::render(&mut meta_text, ctx);
        }
    }

    fn render_preview(&self, ctx: &mut UIRenderContext, bounds: Rect) {
        let mut preview = crate::AssetPreviewView::new(
            self.config.item.asset_type,
            self.config.item.preview.clone(),
        )
        .position(bounds.x, bounds.y)
        .size(bounds.width, bounds.height);
        Component::render(&mut preview, ctx);
    }
}
