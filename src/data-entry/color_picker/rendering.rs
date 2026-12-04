//! 原颜色预览、透明棋盘与预设弹层绘制。
use super::*;
impl ColorPicker {
    pub(super) fn display_value(&self) -> String {
        let color = Self::normalize_color(self.config.color);
        if self.config.show_alpha && color[3] < 0.999 {
            format!(
                "#{:02X}{:02X}{:02X} {:>3}%",
                (color[0] * 255.0).round() as u8,
                (color[1] * 255.0).round() as u8,
                (color[2] * 255.0).round() as u8,
                (color[3] * 100.0).round() as u8
            )
        } else {
            format!(
                "#{:02X}{:02X}{:02X}",
                (color[0] * 255.0).round() as u8,
                (color[1] * 255.0).round() as u8,
                (color[2] * 255.0).round() as u8
            )
        }
    }

    pub(super) fn draw_checkerboard(&self, ctx: &mut UIRenderContext, rect: Rect, cell: f32) {
        let light = [1.0, 1.0, 1.0, 1.0];
        let dark = [0.82, 0.82, 0.82, 1.0];
        let cols = (rect.width / cell).ceil() as usize;
        let rows = (rect.height / cell).ceil() as usize;
        for row in 0..rows {
            for col in 0..cols {
                let x = rect.x + col as f32 * cell;
                let y = rect.y + row as f32 * cell;
                let width = (rect.right() - x).min(cell).max(0.0);
                let height = (rect.bottom() - y).min(cell).max(0.0);
                ctx.fill_rounded_rect(
                    Rect::new(x, y, width, height),
                    width,
                    height,
                    0.0,
                    if (row + col) % 2 == 0 { light } else { dark },
                );
            }
        }
    }

    pub(super) fn render_color_swatch(
        &self,
        ctx: &mut UIRenderContext,
        rect: Rect,
        color: [f32; 4],
    ) {
        self.draw_checkerboard(ctx, rect, 5.0);
        ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, color);
    }

    pub(super) fn render_popup(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();
        let popup = self.popup_bounds();
        ctx.fill_rounded_rect(
            popup,
            popup.width,
            popup.height,
            8.0,
            theme.colors.bg_elevated,
        );
        ctx.stroke_rounded_rect(popup, 8.0, 1.0, theme.colors.border_secondary, None);

        let preview = Rect::new(
            popup.x + POPUP_PADDING,
            popup.y + POPUP_PADDING,
            PREVIEW_SIZE,
            PREVIEW_SIZE,
        );
        self.render_color_swatch(ctx, preview, self.config.color);
        ctx.draw_text_overlay(
            &self.display_value(),
            Point::new(preview.right() + 8.0, preview.y + PREVIEW_SIZE / 2.0),
            TextAlign::Left,
            TextBaseline::Middle,
            theme.colors.text_primary,
            13.0,
        );

        for (index, color) in self
            .config
            .presets
            .iter()
            .copied()
            .enumerate()
            .take(self.visible_preset_count())
        {
            let rect = self.swatch_rect(index);
            let hovered = self.hovered_target == Some(ColorPickerTarget::Swatch(index));
            let pressed = self.pressed_target == Some(ColorPickerTarget::Swatch(index));
            let selected = self.selected_swatch == Some(index);

            if hovered || pressed || selected {
                let ring = Rect::new(
                    rect.x - 3.0,
                    rect.y - 3.0,
                    rect.width + 6.0,
                    rect.height + 6.0,
                );
                ctx.fill_rounded_rect(
                    ring,
                    ring.width,
                    ring.height,
                    7.0,
                    if pressed {
                        theme.colors.primary_bg_hover
                    } else {
                        theme.colors.primary_bg
                    },
                );
            }

            self.render_color_swatch(ctx, rect, color);
            ctx.stroke_rounded_rect(
                rect,
                4.0,
                if selected { 2.0 } else { 1.0 },
                if selected {
                    theme.colors.primary
                } else {
                    theme.colors.border_secondary
                },
                None,
            );

            if selected {
                let _ = ctx.draw_semantic_icon(
                    SemanticIcon::Confirm,
                    Point::new(rect.x + 7.0, rect.y + 7.0),
                    14.0,
                    if color[0] + color[1] + color[2] > 1.8 {
                        theme.colors.text_primary
                    } else {
                        theme.colors.white
                    },
                );
            }
        }

        self.render_spectrum(ctx);
        for i in 0..5 {
            if i == 4 && !self.config.show_alpha {
                continue;
            }
            if i > 0 {
                let r = self.field_rect(i);
                ctx.draw_text(
                    ["", "R", "G", "B", "A"][i],
                    Point::new(r.x, r.y - 8.0),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    theme.colors.text_secondary,
                    11.0,
                );
            }
            Component::render(&mut self.fields[i], ctx);
        }
        // 按钮复用共用视觉；交互身份和瞬态仍由本Picker持有，不把非Send回调移入宿主作者快照。
        for confirm in [false, true] {
            let r = self.button_rect(confirm);
            let target = if confirm {
                ColorPickerTarget::Confirm
            } else {
                ColorPickerTarget::Cancel
            };
            let mut button = if confirm {
                crate::Button::primary(crate::t("common.ok"))
            } else {
                crate::Button::new(crate::ButtonConfig::new(crate::t("common.cancel")))
            };
            button = button.position(r.x, r.y).size(r.width, r.height);
            button.hovered = self.hovered_target == Some(target);
            Component::render(&mut button, ctx);
        }
    }
}
