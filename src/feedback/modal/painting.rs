//! painting：复用原类型和状态，保留原执行顺序。
use super::*;

impl Modal {
    /// 渲染 Modal
    pub(super) fn render_modal(
        &mut self,
        ctx: &mut UIRenderContext,
        viewport_width: f32,
        viewport_height: f32,
    ) {
        if !self.open {
            return;
        }
        let colors = ctx.theme.colors.clone();

        self.ok_button_rect = None;
        self.cancel_button_rect = None;
        self.close_button_rect = None;
        self.custom_button_rects.clear();

        // 渲染遮罩
        if self.config.mask {
            self.mask_rect = Some(Rect {
                x: 0.0,
                y: 0.0,
                width: viewport_width,
                height: viewport_height,
            });
            ctx.fill_rounded_rect(
                Rect::new(0.0, 0.0, viewport_width, viewport_height),
                viewport_width,
                viewport_height,
                0.0,
                colors.bg_mask,
            );
        } else {
            self.mask_rect = None;
        }

        // 计算 Modal 位置
        let dialog = self.dialog_rect();
        let modal_width = dialog.width;
        let modal_height = dialog.height;
        let modal_x = dialog.x;
        let modal_y = dialog.y;

        self.modal_rect = Some(Rect {
            x: modal_x,
            y: modal_y,
            width: modal_width,
            height: modal_height,
        });
        // 渲染 Modal 背景
        ctx.fill_rounded_rect(
            Rect::new(modal_x, modal_y, modal_width, modal_height),
            modal_width,
            modal_height,
            0.0,
            colors.bg_dialog,
        );

        // 渲染阴影效果（多层半透明矩形模拟）
        for i in 1..=3 {
            let offset = i as f32 * 2.0;
            let alpha = 0.1 - (i as f32 * 0.02);
            ctx.fill_rounded_rect(
                Rect::new(
                    modal_x - offset,
                    modal_y + offset,
                    modal_width + offset * 2.0,
                    modal_height + offset,
                ),
                modal_width + offset * 2.0,
                modal_height + offset,
                0.0,
                [0.0, 0.0, 0.0, alpha],
            );
        }

        let padding = 24.0;
        let header_height = 56.0;

        // 渲染头部
        if !self.config.title.is_empty() {
            // 头部背景
            ctx.fill_rounded_rect(
                Rect::new(modal_x, modal_y, modal_width, header_height),
                modal_width,
                header_height,
                0.0,
                colors.bg_dialog,
            );

            // 渲染图标（对于特殊类型的 Modal）
            if self.modal_type != ModalType::Default {
                let icon_x = modal_x + padding;
                let icon_y = modal_y + (header_height - 22.0) / 2.0;
                self.render_icon(ctx, icon_x, icon_y, 22.0);

                // 标题（带图标时需要偏移）
                ctx.draw_text_overlay(
                    &self.config.title,
                    Point::new(modal_x + padding + 32.0, modal_y + header_height / 2.0),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    colors.text_primary,
                    16.0,
                );
            } else {
                // 标题（无图标）
                ctx.draw_text_overlay(
                    &self.config.title,
                    Point::new(modal_x + padding, modal_y + header_height / 2.0),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    colors.text_primary,
                    16.0,
                );
            }

            // 渲染关闭按钮
            if self.config.closable {
                let close_size = 22.0;
                let close_x = modal_x + modal_width - padding - close_size;
                let close_y = modal_y + (header_height - close_size) / 2.0;

                self.close_button_rect = Some(Rect {
                    x: close_x,
                    y: close_y,
                    width: close_size,
                    height: close_size,
                });

                // 关闭按钮背景（hover 时显示）
                if self.hover_close {
                    ctx.fill_rounded_rect(
                        Rect::new(
                            close_x - 4.0,
                            close_y - 4.0,
                            close_size + 8.0,
                            close_size + 8.0,
                        ),
                        close_size + 8.0,
                        close_size + 8.0,
                        0.0,
                        colors.component,
                    );
                }

                let icon_color = if self.hover_close {
                    colors.text_primary
                } else {
                    colors.text_tertiary
                };
                let _ = ctx.draw_semantic_icon(
                    SemanticIcon::Close,
                    Point::new(close_x + 3.0, close_y + 3.0),
                    close_size - 6.0,
                    icon_color,
                );
            }

            // 头部底部分割线
            ctx.draw_line(
                Point::new(modal_x, modal_y + header_height),
                Point::new(modal_x + modal_width, modal_y + header_height),
                1.0,
                colors.border_secondary,
            );
        }

        // 渲染内容区域
        let content_y = modal_y + header_height + padding;
        ctx.draw_text_overlay(
            &self.config.content,
            Point::new(modal_x + padding, content_y),
            TextAlign::Left,
            TextBaseline::Top,
            colors.text_primary,
            14.0,
        );

        // 渲染底部
        if let Some(footer) = self.config.footer.clone() {
            let footer_height = 56.0;
            let footer_y = modal_y + modal_height - footer_height;

            // 底部顶部分割线
            ctx.draw_line(
                Point::new(modal_x, footer_y),
                Point::new(modal_x + modal_width, footer_y),
                1.0,
                colors.border_secondary,
            );

            match footer {
                ModalFooter::Default => {
                    self.render_default_footer(ctx, modal_x, footer_y, modal_width, footer_height);
                }
                ModalFooter::Custom(buttons) => {
                    self.render_custom_footer(
                        ctx,
                        modal_x,
                        footer_y,
                        modal_width,
                        footer_height,
                        &buttons,
                    );
                }
                ModalFooter::None => {}
            }
        }
    }

    /// 渲染图标
    pub(super) fn render_icon(&self, ctx: &mut UIRenderContext, x: f32, y: f32, size: f32) {
        let colors = ctx.theme.colors.clone();
        let (icon, color) = match self.modal_type {
            ModalType::Info => (SemanticIcon::Info, colors.info),
            ModalType::Success => (SemanticIcon::Success, colors.success),
            ModalType::Error => (SemanticIcon::Failure, colors.error),
            ModalType::Warning | ModalType::Confirm => (SemanticIcon::Warning, colors.warning),
            ModalType::Default => (SemanticIcon::Info, colors.text_tertiary),
        };
        let _ = ctx.draw_semantic_icon(icon, Point::new(x, y), size, color);
    }
}
