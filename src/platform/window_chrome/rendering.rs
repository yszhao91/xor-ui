//! 原生窗口控制符号、悬停与键盘焦点绘制。
use super::*;
impl WindowChrome {
    pub(super) fn render_window_chrome(&mut self, ctx: &mut UIRenderContext) {
        Component::render(&mut self.buttons, ctx);
        let (offset, _) = self.buttons.transform.local_transform.translation();
        for key in ["minimize", "maximize", "close"] {
            let Some(rect) = self.buttons.item_rect(key) else {
                continue;
            };
            let rect = Rect::new(offset + rect.x, rect.y, rect.width, rect.height);
            let hovered = self.buttons.hovered_key() == Some(key);
            let color = if key == "close" && hovered {
                ctx.fill_rounded_rect(rect, rect.width, rect.height, 0.0, [0.77, 0.16, 0.2, 1.0]);
                [1.0, 1.0, 1.0, 1.0]
            } else {
                ctx.theme.colors.text_primary
            };
            let x = rect.x + rect.width / 2.0;
            let y = rect.y + rect.height / 2.0;
            let mut line = |a: (f32, f32), b: (f32, f32)| {
                ctx.draw_line(
                    crate::Point::new(a.0, a.1),
                    crate::Point::new(b.0, b.1),
                    1.0,
                    color,
                )
            };
            match key {
                "minimize" => line((x - 5.0, y), (x + 5.0, y)),
                "close" => {
                    line((x - 5.0, y - 5.0), (x + 5.0, y + 5.0));
                    line((x + 5.0, y - 5.0), (x - 5.0, y + 5.0));
                }
                _ => {
                    let (x, y) = if self.maximized {
                        (x - 1.0, y + 1.0)
                    } else {
                        (x, y)
                    };
                    for (a, b) in [
                        ((x - 4.0, y - 4.0), (x + 4.0, y - 4.0)),
                        ((x + 4.0, y - 4.0), (x + 4.0, y + 4.0)),
                        ((x + 4.0, y + 4.0), (x - 4.0, y + 4.0)),
                        ((x - 4.0, y + 4.0), (x - 4.0, y - 4.0)),
                    ] {
                        line(a, b);
                    }
                    if self.maximized {
                        line((x - 2.0, y - 6.0), (x + 6.0, y - 6.0));
                        line((x + 6.0, y - 6.0), (x + 6.0, y + 2.0));
                    }
                }
            }
        }
        if self.focused
            && let Some(rect) = self
                .buttons
                .item_rect(["minimize", "maximize", "close"][self.focus_index])
        {
            let (x, _) = self.buttons.transform.local_transform.translation();
            let marker = Rect::new(
                x + rect.x + 6.0,
                rect.bottom() - 3.0,
                rect.width - 12.0,
                2.0,
            );
            ctx.fill_rounded_rect(
                marker,
                marker.width,
                marker.height,
                0.0,
                ctx.theme.colors.primary,
            );
        }
        if let Some(key) = self.buttons.hovered_key()
            && let Some(item) = self.buttons.items.iter().find(|item| item.key == key)
            && let Some(rect) = self.buttons.item_rect(key)
        {
            let label = item.tooltip.clone().unwrap_or_default();
            let mut tooltip = crate::Tooltip::new("", label)
                .show_trigger(false)
                .placement(crate::TooltipPlacement::Bottom)
                .position(offset + rect.x + rect.width / 2.0, rect.bottom() + 4.0);
            tooltip.set_open(true);
            Component::render(&mut tooltip, ctx);
        }
    }
}
