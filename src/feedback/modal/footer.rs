//! footer：复用原类型和状态，保留原执行顺序。
use super::*;

impl Modal {
    /// 渲染默认底部（确定和取消按钮）
    pub(super) fn render_default_footer(
        &mut self,
        ctx: &mut UIRenderContext,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) {
        let button_height = 32.0;
        let button_spacing = 8.0;
        let padding = 16.0;

        // 计算按钮宽度
        let cancel_button_width = 80.0;
        let ok_button_width = 80.0;

        // 取消按钮位置（右侧第二个）
        let cancel_x = x + width - padding - ok_button_width - button_spacing - cancel_button_width;
        let cancel_y = y + (height - button_height) / 2.0;

        self.cancel_button_rect = Some(Rect {
            x: cancel_x,
            y: cancel_y,
            width: cancel_button_width,
            height: button_height,
        });

        let cancel_button = FooterButton {
            text: self.config.cancel_text.clone(),
            button_type: ButtonType::Default,
            loading: false,
            disabled: false,
        };
        self.render_button(
            ctx,
            self.cancel_button_rect.unwrap(),
            &cancel_button,
            self.hover_cancel,
        );

        // 确定按钮位置（最右侧）
        let ok_x = x + width - padding - ok_button_width;
        let ok_y = y + (height - button_height) / 2.0;

        self.ok_button_rect = Some(Rect {
            x: ok_x,
            y: ok_y,
            width: ok_button_width,
            height: button_height,
        });

        let ok_button = FooterButton {
            text: self.config.ok_text.clone(),
            button_type: self.config.ok_type,
            loading: self.config.confirm_loading,
            disabled: false,
        };
        self.render_button(ctx, self.ok_button_rect.unwrap(), &ok_button, self.hover_ok);
    }

    /// 渲染自定义底部
    pub(super) fn render_custom_footer(
        &mut self,
        ctx: &mut UIRenderContext,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        buttons: &[FooterButton],
    ) {
        let button_height = 32.0;
        let button_spacing = 8.0;
        let padding = 16.0;
        let button_width = 80.0;

        if buttons.is_empty() {
            self.hover_custom_buttons.clear();
            self.custom_button_rects.clear();
            return;
        }

        let total_width =
            buttons.len() as f32 * button_width + (buttons.len() - 1) as f32 * button_spacing;
        let mut current_x = x + width - padding - total_width;
        let button_y = y + (height - button_height) / 2.0;

        if self.hover_custom_buttons.len() != buttons.len() {
            self.hover_custom_buttons.resize(buttons.len(), false);
        }
        self.custom_button_rects.clear();

        for (i, button) in buttons.iter().enumerate() {
            let is_hover = self.hover_custom_buttons.get(i).copied().unwrap_or(false);
            self.custom_button_rects.push(Rect {
                x: current_x,
                y: button_y,
                width: button_width,
                height: button_height,
            });

            self.render_button(
                ctx,
                Rect::new(current_x, button_y, button_width, button_height),
                button,
                is_hover,
            );

            if i == 0 && buttons.len() == 1 {
                self.ok_button_rect = Some(Rect {
                    x: current_x,
                    y: button_y,
                    width: button_width,
                    height: button_height,
                });
            }

            current_x += button_width + button_spacing;
        }
    }

    /// 渲染按钮
    pub(super) fn render_button(
        &self,
        ctx: &mut UIRenderContext,
        rect: Rect,
        button: &FooterButton,
        is_hover: bool,
    ) {
        let colors = ctx.theme.colors.clone();
        let Rect {
            x,
            y,
            width,
            height,
        } = rect;
        let FooterButton {
            text,
            button_type,
            loading: is_loading,
            disabled: is_disabled,
        } = button;
        let (bg_color, text_color, border_color) = if *is_disabled {
            (
                colors.component,
                colors.text_disabled,
                colors.border_disabled,
            )
        } else {
            match *button_type {
                ButtonType::Primary => {
                    if is_hover {
                        (
                            colors.primary_hover,
                            colors.text_on_primary,
                            colors.primary_hover,
                        )
                    } else {
                        (colors.primary, colors.text_on_primary, colors.primary)
                    }
                }
                ButtonType::Default => {
                    if is_hover {
                        (
                            colors.bg_container,
                            colors.primary_hover,
                            colors.primary_hover,
                        )
                    } else {
                        (colors.bg_container, colors.text_primary, colors.border)
                    }
                }
                _ => (colors.bg_container, colors.text_primary, colors.border),
            }
        };

        // 绘制按钮背景
        ctx.fill_rounded_rect(Rect::new(x, y, width, height), width, height, 0.0, bg_color);

        // 绘制边框
        ctx.stroke_rounded_rect(Rect::new(x, y, width, height), 0.0, 1.0, border_color, None);

        // 绘制加载动画或文本
        if *is_loading {
            let spinner_size = 14.0;
            let spinner_x = x + (width - spinner_size) / 2.0 - 20.0;
            let spinner_y = y + (height - spinner_size) / 2.0;

            let _ = ctx.draw_semantic_icon(
                SemanticIcon::Loading,
                Point::new(spinner_x, spinner_y),
                spinner_size,
                text_color,
            );
        }

        // 绘制文本
        ctx.draw_text_overlay(
            text,
            Point::new(x + width / 2.0, y + height / 2.0),
            TextAlign::Center,
            TextBaseline::Middle,
            text_color,
            14.0,
        );
    }
}
