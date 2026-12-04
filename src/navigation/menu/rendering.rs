//! 主菜单和窗口内级联弹层的分列、裁剪绘制。
use super::*;

impl Menu {
    pub(super) fn render_menu(&mut self, ctx: &mut UIRenderContext) {
        // 保存真实窗口在本地坐标的布局约束，绘制与后续命中使用同一面板几何。
        let (dx, dy) = ctx.get_current_transform();
        self.viewport = Some(Rect::new(-dx, -dy, ctx.width as f32, ctx.height as f32));
        let theme = match self.config.theme {
            MenuTheme::Auto => ctx.theme.clone(),
            MenuTheme::Light => Theme::light(),
            MenuTheme::Dark => Theme::dark(),
        };
        let colors = self.colors(&theme);
        for (index, rect) in self.item_rects() {
            let Some(item) = self.items.get(index) else {
                continue;
            };
            if item.separator {
                ctx.draw_line(
                    Point::new(rect.x + rect.width / 2.0, rect.y + 8.0),
                    Point::new(rect.x + rect.width / 2.0, rect.bottom() - 8.0),
                    1.0,
                    colors.border,
                );
                continue;
            }
            let open = self.open_key.as_deref() == Some(item.key.as_str());
            if open || self.pressed_key.as_deref() == Some(item.key.as_str()) {
                ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, colors.active_bg);
            } else if self.hovered_key.as_deref() == Some(item.key.as_str()) {
                ctx.fill_rounded_rect(rect, rect.width, rect.height, 4.0, colors.hover_bg);
            }
            let color = if item.disabled {
                colors.disabled_text
            } else if item.danger {
                theme.colors.error
            } else if open {
                colors.active_text
            } else {
                colors.item_text
            };
            let horizontal = self.config.mode == MenuMode::Horizontal;
            let leading = if item.icon.is_some() || item.checked {
                22.0
            } else {
                0.0
            };
            // 顶部菜单用完整标题表达入口；级联箭头只占用竖向菜单的尾列。
            let branch = !horizontal && !item.children.is_empty();
            let group =
                ctx.measure_text(&item.label, 13.0) + leading + if branch { 16.0 } else { 0.0 };
            let left = if horizontal {
                rect.x + (rect.width - group).max(16.0) / 2.0
            } else {
                rect.x + 12.0
            };
            ctx.push_clip(rect);
            if item.checked {
                let center = rect.y + rect.height / 2.0;
                ctx.draw_line(
                    Point::new(left + 2.0, center),
                    Point::new(left + 5.0, center + 3.0),
                    1.5,
                    color,
                );
                ctx.draw_line(
                    Point::new(left + 5.0, center + 3.0),
                    Point::new(left + 13.0, center - 5.0),
                    1.5,
                    color,
                );
            } else if let Some(icon) = item.icon {
                let _ = ctx.draw_semantic_icon(
                    icon,
                    Point::new(left, rect.y + (rect.height - 16.0) / 2.0),
                    16.0,
                    color,
                );
            }
            let text_rect = Rect::new(
                left + leading,
                rect.y,
                (rect.right() - 8.0 - if branch { 16.0 } else { 0.0 } - left - leading).max(0.0),
                rect.height,
            );
            ctx.push_clip(text_rect);
            let fitted = crate::core::text_fit::fit_text(ctx, &item.label, text_rect.width, 13.0);
            ctx.draw_text(
                &fitted,
                Point::new(text_rect.x, rect.y + rect.height / 2.0),
                TextAlign::Left,
                TextBaseline::Middle,
                color,
                13.0,
            );
            ctx.pop_clip();
            if branch {
                let _ = ctx.draw_semantic_icon(
                    if horizontal {
                        crate::core::SemanticIcon::ChevronDown
                    } else {
                        crate::core::SemanticIcon::ChevronRight
                    },
                    Point::new(rect.right() - 18.0, rect.y + (rect.height - 10.0) / 2.0),
                    10.0,
                    color,
                );
            }
            ctx.pop_clip();
        }
        ctx.with_elevated_render_layer(RenderLayer::POPOVER.z_index(), |ctx| {
            ctx.with_popup_clip(|ctx| {
                for (depth, panel) in self.open_panels().into_iter().enumerate() {
                    paint_popup_surface(ctx, panel.rect, &theme);
                    ctx.push_clip(panel.rect);
                    for row in panel.rows {
                        let item = row.item;
                        paint_popup_row(
                            ctx,
                            row.rect,
                            PopupRow {
                                label: &item.label,
                                shortcut: item.shortcut.as_deref(),
                                icon: item.icon,
                                disabled: item.disabled,
                                danger: item.danger,
                                checked: item.checked,
                                separator: item.separator,
                                branch: !item.children.is_empty(),
                                hovered: self.focused_panel == depth
                                    && self.hovered_key.as_deref() == Some(item.key.as_str()),
                            },
                            &theme,
                        );
                    }
                    paint_popup_scrollbar(
                        ctx,
                        panel.rect,
                        panel.scroll_offset,
                        panel.max_scroll,
                        &theme,
                    );
                    ctx.pop_clip();
                }
            });
        });
    }
}
