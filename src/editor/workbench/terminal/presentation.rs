//! 终端正文与会话选择共用几何；窄侧栏改横向会话条，保留完整输入宽度。
use super::*;
use crate::editor::workbench::{panels::drawing::draw_label, state::EditorWorkbenchState};
const SESSION_LIST_WIDTH: f32 = 144.0;
fn narrow(rect: Rect) -> bool {
    rect.width < 420.0
}
pub(in crate::editor::workbench) fn screen(rect: Rect, count: usize) -> Rect {
    let horizontal = count > 1 && narrow(rect);
    Rect::new(
        rect.x,
        rect.y + if horizontal { 28.0 } else { 0.0 },
        (rect.width
            - if count > 1 && !horizontal {
                SESSION_LIST_WIDTH
            } else {
                0.0
            })
        .max(0.0),
        (rect.height - if horizontal { 28.0 } else { 0.0 }).max(0.0),
    )
}
pub(super) fn row(rect: Rect, index: usize, count: usize) -> Rect {
    if narrow(rect) {
        let width = rect.width / count.max(1) as f32;
        Rect::new(rect.x + index as f32 * width, rect.y, width, 26.0)
    } else {
        Rect::new(
            rect.right() - SESSION_LIST_WIDTH,
            rect.y + index as f32 * 24.0,
            SESSION_LIST_WIDTH,
            24.0,
        )
    }
}
pub(in crate::editor::workbench) fn render(
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &mut EditorWorkbenchState,
) {
    let colors = theme::editor_colors(&ctx.theme);
    let terminal = &mut state.terminal;
    let count = terminal.entries.len();
    for (index, (id, _)) in terminal.entries.iter().enumerate().filter(|_| count > 1) {
        let bounds = row(rect, index, count);
        if bounds.bottom() > rect.bottom() {
            break;
        }
        if index == terminal.active {
            panels::drawing::draw_panel_block(ctx, bounds, 0.0, colors.active_surface);
        }
        ctx.push_clip(bounds);
        let _ = ctx.draw_icon_key(
            "codicon:terminal-powershell",
            Point::new(bounds.x + 6.0, bounds.y + 4.0),
            16.0,
            colors.text,
        );
        draw_label(
            ctx,
            &if bounds.width > 105.0 {
                format!("{id}: PowerShell")
            } else {
                id.to_string()
            },
            bounds.x + 26.0,
            bounds.y + 16.0,
            12.0,
            colors.text,
        );
        ctx.pop_clip();
    }
    terminal.set_bounds(screen(rect, count));
    terminal.update_transform(&Transform2D::identity());
    Component::render(&mut **terminal, ctx);
}
