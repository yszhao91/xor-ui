//! VT 网格逐字符着色，宽字符占两格；不以比例字体累计位置模拟终端列。
use super::*;
use crate::core::{Point, TextAlign, TextBaseline};
impl TerminalView {
    pub(super) fn render_terminal(&mut self, ctx: &mut UIRenderContext) {
        let handle = self.handle.clone();
        let buffer = handle.lock();
        let screen = buffer.parser.screen();
        // 原render不隐式synchronize；核验与绘制须共享这一VT锁。
        self.revoke_stale_cells(&buffer);
        let background = ctx.theme.colors.bg_container;
        let foreground = ctx.theme.colors.text_primary;
        let rect = self.local_bounds();
        ctx.fill_rounded_rect(rect, rect.width, rect.height, 0.0, background);
        ctx.push_clip(rect);
        let (rows, cols) = screen.size();
        for row in 0..rows {
            for col in 0..cols {
                let Some(cell) = screen.cell(row, col) else {
                    continue;
                };
                if cell.is_wide_continuation() {
                    continue;
                }
                let x = 8.0 + col as f32 * TERMINAL_CELL_WIDTH;
                let y = 4.0 + row as f32 * TERMINAL_LINE_HEIGHT;
                let width = TERMINAL_CELL_WIDTH * if cell.is_wide() { 2.0 } else { 1.0 };
                let mut fg = color(cell.fgcolor(), foreground);
                let mut bg = color(cell.bgcolor(), background);
                if cell.inverse() {
                    std::mem::swap(&mut fg, &mut bg);
                }
                let selected = self
                    .selection
                    .as_ref()
                    .is_some_and(|selection| selection.contains((row, col)));
                if selected {
                    bg = ctx.theme.colors.primary_bg;
                }
                let cell_rect = Rect::new(x, y, width, TERMINAL_LINE_HEIGHT);
                if bg != background {
                    ctx.fill_rounded_rect(cell_rect, width, TERMINAL_LINE_HEIGHT, 0.0, bg);
                }
                if !cell.contents().is_empty() {
                    ctx.push_clip(cell_rect);
                    ctx.draw_styled_text_at_baseline(
                        cell.contents(),
                        Point::new(x, y + 14.0),
                        fg,
                        14.0,
                        crate::core::font::FontTextStyle {
                            monospace: true,
                            bold: cell.bold(),
                            italic: cell.italic(),
                            ..Default::default()
                        },
                    );
                    ctx.pop_clip();
                }
            }
        }
        if self.focused && !screen.hide_cursor() && screen.scrollback() == 0 {
            let (row, col) = screen.cursor_position();
            let rect = Rect::new(
                8.0 + col as f32 * TERMINAL_CELL_WIDTH,
                4.0 + row as f32 * TERMINAL_LINE_HEIGHT,
                2.0,
                TERMINAL_LINE_HEIGHT,
            );
            ctx.fill_rounded_rect(rect, rect.width, rect.height, 0.0, foreground);
        }
        let status = crate::core::text_fit::fit_text(
            ctx,
            &buffer.status,
            (self.bounds.0 - 16.0).max(0.0),
            11.0,
        );
        ctx.draw_text(
            &status,
            Point::new(8.0, self.bounds.1 - 15.0),
            TextAlign::Left,
            TextBaseline::Middle,
            ctx.theme.colors.text_secondary,
            11.0,
        );
        ctx.pop_clip();
    }
}
fn color(value: vt100::Color, default: [f32; 4]) -> [f32; 4] {
    match value {
        vt100::Color::Default => default,
        vt100::Color::Rgb(r, g, b) => [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0],
        vt100::Color::Idx(index) => {
            const ANSI: [[u8; 3]; 16] = [
                [0, 0, 0],
                [205, 49, 49],
                [13, 188, 121],
                [229, 229, 16],
                [36, 114, 200],
                [188, 63, 188],
                [17, 168, 205],
                [229, 229, 229],
                [102, 102, 102],
                [241, 76, 76],
                [35, 209, 139],
                [245, 245, 67],
                [59, 142, 234],
                [214, 112, 214],
                [41, 184, 219],
                [255, 255, 255],
            ];
            let rgb = if index < 16 {
                ANSI[index as usize]
            } else if index >= 232 {
                [8 + (index - 232) * 10; 3]
            } else {
                let value = index - 16;
                let channel = |n: u8| if n == 0 { 0 } else { 55 + n * 40 };
                [
                    channel(value / 36),
                    channel(value / 6 % 6),
                    channel(value % 6),
                ]
            };
            [
                rgb[0] as f32 / 255.0,
                rgb[1] as f32 / 255.0,
                rgb[2] as f32 / 255.0,
                1.0,
            ]
        }
    }
}
