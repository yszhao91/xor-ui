//! 共用面板空态：解释当前状态，保持窄面板和低高度区域中的文字边界。
use super::{draw_label, editor_colors};
use xor_ui::core::{Point, Rect, SemanticIcon, UIRenderContext, text_fit::fit_text};

pub(super) fn render(
    ctx: &mut UIRenderContext,
    rect: Rect,
    icon: SemanticIcon,
    title: &str,
    hint: &str,
) {
    if rect.width < 40.0 || rect.height < 28.0 {
        return;
    }
    let colors = editor_colors(&ctx.theme);
    let show_icon = rect.height >= 112.0;
    let content_height = if show_icon { 96.0 } else { 48.0 };
    let top = rect.y + (rect.height - content_height).max(0.0) * 0.5;
    let title_y = top + if show_icon { 55.0 } else { 14.0 };
    ctx.push_clip(rect);
    if show_icon {
        let _ = ctx.draw_semantic_icon(
            icon,
            Point::new(rect.x + rect.width * 0.5 - 14.0, top + 4.0),
            28.0,
            colors.subtle_text,
        );
    }
    for (text, y, size, color) in [
        (title, title_y, 13.0, colors.text),
        (hint, title_y + 23.0, 12.0, colors.subtle_text),
    ] {
        if y + 7.0 > rect.bottom() {
            continue;
        }
        let fitted = fit_text(ctx, text, rect.width - 24.0, size);
        let x = rect.x + (rect.width - ctx.measure_text(&fitted, size)) * 0.5;
        draw_label(ctx, &fitted, x, y, size, color);
    }
    ctx.pop_clip();
}
