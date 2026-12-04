//! 工具栏主题呈现；颜色取自当前渲染上下文。
use super::*;
use crate::core::{TextAlign, TextBaseline};
use crate::general::{StyledSurface, StyledText};

impl Toolbar {
    pub(super) fn render_toolbar(&mut self, ctx: &mut UIRenderContext) {
        let colors = ctx.theme.colors.clone();
        let quiet = self.config.appearance != ToolbarAppearance::Outlined;

        if self.config.show_surface {
            let surface = Rect::new(0.0, 0.0, self.size.0, self.size.1);
            let mut surface = StyledSurface::from_rect(surface).style(
                StyleProps::new()
                    .size(surface.width, surface.height)
                    .background(colors.bg_elevated),
            );
            Component::render(&mut surface, ctx);

            let mut border =
                StyledSurface::from_rect(Rect::new(0.0, self.size.1 - 1.0, self.size.0, 1.0))
                    .style(
                        StyleProps::new()
                            .size(self.size.0, 1.0)
                            .background(colors.border),
                    );
            Component::render(&mut border, ctx);
        }

        let hovered = self.hovered_key.as_deref();
        let pressed = self.pressed_key.as_deref();

        if self.config.appearance == ToolbarAppearance::Ribbon {
            super::ribbon::render_context_band(ctx, self.size);
        }

        for (index, rect, style) in self.item_layouts() {
            let Some(item) = self.items.get(index) else {
                continue;
            };
            if self.viewport.is_some_and(|view| {
                rect.bottom() <= view.y
                    || rect.y >= view.bottom()
                    || rect.right() <= view.x
                    || rect.x >= view.right()
            }) {
                continue;
            }
            if rect.width <= 0.0 || rect.height <= 0.0 {
                continue;
            }

            if item.kind == ToolbarItemKind::Separator {
                let mut separator = StyledSurface::from_rect(rect).style(
                    StyleProps::new()
                        .size(rect.width, rect.height)
                        .background(colors.border),
                );
                Component::render(&mut separator, ctx);
                continue;
            }

            if item.kind == ToolbarItemKind::GroupLabel {
                if self.config.appearance == ToolbarAppearance::GroupFlow {
                    self.render_flow_group(ctx, item, rect);
                    continue;
                }
                if self.config.appearance.has_groups() {
                    ctx.push_clip(rect);
                    let fitted =
                        crate::core::text_fit::fit_text(ctx, &item.label, rect.width, 10.0);
                    ctx.draw_text(
                        &fitted,
                        Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
                        TextAlign::Center,
                        TextBaseline::Middle,
                        colors.text_secondary,
                        10.0,
                    );
                    ctx.pop_clip();
                    continue;
                }
                let mut label = StyledText::new(&item.label)
                    .position(rect.x, rect.y + rect.height / 2.0 - 10.0)
                    .align(TextAlign::Center)
                    .baseline(TextBaseline::Middle)
                    .style(
                        StyleProps::new()
                            .size(rect.width, 20.0)
                            .color(colors.text_tertiary)
                            .font_size(11.0),
                    );
                Component::render(&mut label, ctx);
                continue;
            }

            let is_hovered = hovered == Some(item.key.as_str());
            let is_pressed = pressed == Some(item.key.as_str());
            let primary = item.primary || self.config.appearance == ToolbarAppearance::Primary;

            let bg = if quiet && item.disabled {
                colors.transparent
            } else if item.disabled {
                colors.bg_elevated
            } else if primary {
                if is_pressed {
                    colors.primary_active
                } else if is_hovered {
                    colors.primary_hover
                } else {
                    colors.primary
                }
            } else if item.active && self.config.appearance != ToolbarAppearance::NavigationRail {
                colors.primary_bg
            } else if is_pressed {
                colors.component_active
            } else if is_hovered {
                colors.component_hover
            } else if quiet {
                colors.transparent
            } else {
                colors.bg_container
            };

            let border = if item.active {
                colors.primary
            } else {
                colors.border
            };
            let text = if item.disabled {
                colors.text_disabled
            } else if primary {
                colors.text_on_primary
            } else if self.config.appearance == ToolbarAppearance::NavigationRail {
                if item.active {
                    colors.text_primary
                } else {
                    colors.text_secondary
                }
            } else if item.active {
                colors.primary
            } else {
                colors.text_primary
            };

            let mut button = StyledSurface::from_rect(rect).style(
                StyleProps::new()
                    .size(rect.width, rect.height)
                    .background(bg)
                    .border_radius(
                        if self.config.appearance == ToolbarAppearance::NavigationRail {
                            0.0
                        } else if primary {
                            5.0
                        } else {
                            4.0
                        },
                    )
                    .border_width(
                        if self.config.appearance == ToolbarAppearance::NavigationRail
                            || (quiet && !item.active)
                        {
                            0.0
                        } else {
                            1.0
                        },
                    )
                    .border_color(border),
            );
            Component::render(&mut button, ctx);

            if self.config.appearance == ToolbarAppearance::NavigationRail && item.active {
                let marker = Rect::new(0.0, rect.y + 5.0, 3.0, (rect.height - 10.0).max(0.0));
                ctx.fill_rounded_rect(marker, marker.width, marker.height, 1.5, colors.primary);
            }
            if self.focus_indicator_key() == Some(item.key.as_str()) {
                let focus = if primary {
                    colors.text_on_primary
                } else {
                    colors.primary
                };
                ctx.stroke_rounded_rect(rect, 3.0, 1.0, focus, None);
            }
            if style == super::groups::ToolbarGroupStyle::IconsOnly {
                if let Some(icon) = item.icon_key() {
                    let size = 16.0_f32
                        .min(rect.height - 4.0)
                        .min(rect.width - 4.0)
                        .max(0.0);
                    let _ = ctx.draw_icon_key(
                        icon,
                        Point::new(
                            rect.x + (rect.width - size) * 0.5,
                            rect.y + (rect.height - size) * 0.5,
                        ),
                        size,
                        text,
                    );
                }
                if item.kind == ToolbarItemKind::Dropdown {
                    let _ = ctx.draw_semantic_icon(
                        SemanticIcon::ChevronDown,
                        Point::new(rect.right() - 8.0, rect.bottom() - 8.0),
                        6.0,
                        text,
                    );
                }
                continue;
            }
            if matches!(
                self.config.appearance,
                ToolbarAppearance::Ribbon | ToolbarAppearance::NavigationRail
            ) && !item.placement.is_context()
                && item.icon_key().is_some()
                && !item.label.is_empty()
            {
                super::ribbon::render_tool(ctx, item, rect, text, self.config.icon_size);
                continue;
            }

            if self.config.appearance == ToolbarAppearance::Ribbon
                && item.placement.is_context()
                && item.active
            {
                let mut line = StyledSurface::from_rect(Rect::new(
                    rect.x,
                    rect.bottom() - 2.0,
                    rect.width,
                    2.0,
                ))
                .style(StyleProps::new().background(colors.primary));
                Component::render(&mut line, ctx);
            }

            self.render_item_content(ctx, item, rect, text);
        }
    }
}
