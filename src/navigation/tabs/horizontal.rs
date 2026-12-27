//! 标签条绘制。两种主轴共用命中快照、裁剪、主题和焦点提示。
use super::*;

impl Tabs {
    pub(super) fn render_strip(&mut self, ctx: &mut UIRenderContext) {
        let layout = self.measure_strip(ctx);
        let bar = layout.bar;
        let vertical = self.vertical();
        let start = matches!(
            self.config.tab_placement,
            TabPlacement::Top | TabPlacement::Start
        );
        self.indicator_width = 0.;
        if vertical {
            ctx.fill_rounded_rect(
                bar,
                bar.width,
                bar.height,
                0.,
                ctx.theme.colors.bg_container,
            );
        }
        if self.config.tab_type == TabType::Line {
            let rule = if vertical {
                Rect::new(
                    if start { bar.right() - 1. } else { bar.x },
                    bar.y,
                    1.,
                    bar.height,
                )
            } else {
                Rect::new(
                    bar.x,
                    if start { bar.bottom() - 1. } else { bar.y },
                    bar.width,
                    1.,
                )
            };
            ctx.fill_rounded_rect(
                rule,
                rule.width,
                rule.height,
                0.,
                ctx.theme.colors.border_secondary,
            );
        }
        ctx.push_clip(layout.viewport);
        for (idx, (tab, (_, rect))) in self.tabs.iter().zip(&layout.items).enumerate() {
            if rect.right() <= layout.viewport.x
                || rect.x >= layout.viewport.right()
                || rect.bottom() <= layout.viewport.y
                || rect.y >= layout.viewport.bottom()
            {
                continue;
            }
            let active = tab.key == self.config.active_key;
            ctx.push_clip(*rect);
            self.render_tab(
                ctx,
                tab,
                *rect,
                TabVisualState {
                    active,
                    hovered: self.hovered_tab == Some(idx),
                    disabled: tab.disabled,
                    index: idx,
                },
            );
            if active && self.config.tab_type == TabType::Line {
                let (pos, width) = if vertical {
                    self.calculate_indicator_metrics(rect.y, rect.height)
                } else {
                    self.calculate_indicator_metrics(rect.x, rect.width)
                };
                self.indicator_position = pos;
                self.indicator_width = width.max(0.);
                let ink = if vertical {
                    Rect::new(
                        if start { rect.right() - 2. } else { rect.x },
                        pos,
                        2.,
                        self.indicator_width,
                    )
                } else {
                    Rect::new(
                        pos,
                        if start { rect.bottom() - 2. } else { rect.y },
                        self.indicator_width,
                        2.,
                    )
                };
                let color = if self.theme.ink_bar_color == TabsTheme::default().ink_bar_color {
                    ctx.theme.colors.primary
                } else {
                    self.theme.ink_bar_color
                };
                ctx.fill_rounded_rect(ink, ink.width, ink.height, 1., color);
            }
            if active && self.focused && !tab.disabled && rect.width > 4. && rect.height > 4. {
                ctx.stroke_rounded_rect(
                    Rect::new(rect.x + 2., rect.y + 2., rect.width - 4., rect.height - 4.),
                    2.,
                    1.,
                    ctx.theme.colors.primary,
                    None,
                );
            }
            ctx.pop_clip();
        }
        self.paint_drag(ctx, &layout);
        ctx.pop_clip();
        if !vertical {
            self.render_extra_content(ctx, bar.y, bar.height, self.get_font_size());
        }
        if let Some(add) = layout.add {
            self.render_add_button(ctx, add.x, add.y, add.height);
        }
        self.render_overflow_controls(ctx, &layout);
        self.layout = Some(layout);
    }
}
