//! 主菜单和右键菜单共用的真实字体度量、弹层令牌及独立内容列。
use crate::core::theme::{TextAlign, TextBaseline};
use crate::core::{Point, Rect, SemanticIcon, Theme, UIRenderContext};

// 对照VS Code menu.ts的24px逻辑行高；菜单/右键共享，DPI由原渲染上下文缩放。
pub(crate) const POPUP_ROW_HEIGHT: f32 = 24.0;
pub(crate) const POPUP_FONT_SIZE: f32 = 13.0;

/// 默认UI测量复用同一字体所有者，不扫描字体数据库或估算字符宽度。
pub(crate) fn measure_menu_text(text: &str, size: f32) -> f32 {
    crate::core::font::FontSystem::shared().map_or(0.0, |fonts| fonts.shape_text(text, size).width)
}

/// 只借用原条目，不建立另一份菜单树或业务状态。
pub(crate) struct PopupRow<'a> {
    pub label: &'a str,
    pub shortcut: Option<&'a str>,
    pub icon: Option<SemanticIcon>,
    pub disabled: bool,
    pub danger: bool,
    pub checked: bool,
    pub separator: bool,
    pub branch: bool,
    pub hovered: bool,
}

/// 标签、快捷键、箭头列使用同一套真实测量与矩形约束。
pub(crate) fn popup_columns(
    ctx: &UIRenderContext,
    rect: Rect,
    shortcut: Option<&str>,
) -> (Rect, Rect) {
    let label_x = rect.x + 32.0;
    let end = (rect.right() - 24.0).max(label_x);
    let shortcut_width = shortcut
        .map_or(0.0, |text| ctx.measure_text(text, 12.0))
        .min((rect.width * 0.45).max(0.0));
    let shortcut = Rect::new(end - shortcut_width, rect.y, shortcut_width, rect.height);
    let label_end = if shortcut_width > 0.0 {
        shortcut.x - 12.0
    } else {
        end
    };
    (
        Rect::new(label_x, rect.y, (label_end - label_x).max(0.0), rect.height),
        shortcut,
    )
}

pub(crate) fn paint_popup_surface(ctx: &mut UIRenderContext, rect: Rect, theme: &Theme) {
    ctx.fill_rounded_rect(rect, rect.width, rect.height, 6.0, theme.colors.bg_popover);
    ctx.stroke_rounded_rect(rect, 6.0, 1.0, theme.colors.border, None);
}

pub(crate) fn paint_popup_row(
    ctx: &mut UIRenderContext,
    rect: Rect,
    row: PopupRow<'_>,
    theme: &Theme,
) {
    if row.separator {
        ctx.draw_line(
            Point::new(rect.x + 8.0, rect.y + rect.height / 2.0),
            Point::new(rect.right() - 8.0, rect.y + rect.height / 2.0),
            1.0,
            theme.colors.border,
        );
        return;
    }
    if row.hovered && !row.disabled {
        ctx.fill_rounded_rect(
            rect,
            rect.width,
            rect.height,
            4.0,
            theme.colors.component_hover,
        );
    }
    let color = if row.disabled {
        theme.colors.text_disabled
    } else if row.danger {
        theme.colors.error
    } else {
        theme.colors.text_primary
    };
    ctx.push_clip(rect);
    if row.checked {
        ctx.draw_line(
            Point::new(rect.x + 10.0, rect.y + rect.height / 2.0),
            Point::new(rect.x + 13.0, rect.y + rect.height / 2.0 + 3.0),
            1.5,
            color,
        );
        ctx.draw_line(
            Point::new(rect.x + 13.0, rect.y + rect.height / 2.0 + 3.0),
            Point::new(rect.x + 21.0, rect.y + rect.height / 2.0 - 5.0),
            1.5,
            color,
        );
    } else if let Some(icon) = row.icon {
        let _ = ctx.draw_semantic_icon(
            icon,
            Point::new(rect.x + 8.0, rect.y + (rect.height - 16.0) / 2.0),
            16.0,
            color,
        );
    }
    let (label, shortcut) = popup_columns(ctx, rect, row.shortcut);
    paint_popup_text(
        ctx,
        row.label,
        label,
        color,
        POPUP_FONT_SIZE,
        TextAlign::Left,
    );
    if let Some(text) = row.shortcut {
        paint_popup_text(
            ctx,
            text,
            shortcut,
            if row.disabled {
                color
            } else {
                theme.colors.text_tertiary
            },
            12.0,
            TextAlign::Right,
        );
    }
    if row.branch {
        let _ = ctx.draw_semantic_icon(
            SemanticIcon::ChevronRight,
            Point::new(rect.right() - 20.0, rect.y + (rect.height - 12.0) / 2.0),
            12.0,
            color,
        );
    }
    ctx.pop_clip();
}

fn paint_popup_text(
    ctx: &mut UIRenderContext,
    text: &str,
    rect: Rect,
    color: [f32; 4],
    size: f32,
    align: TextAlign,
) {
    ctx.push_clip(rect);
    let fitted = crate::core::text_fit::fit_text(ctx, text, rect.width, size);
    let mut label = crate::general::StyledText::new(fitted)
        .position(rect.x, rect.y)
        .align(align)
        .baseline(TextBaseline::Middle)
        .overlay(true)
        .style(
            crate::core::StyleProps::new()
                .size(rect.width, rect.height)
                .color(color)
                .font_size(size),
        );
    crate::Component::render(&mut label, ctx);
    ctx.pop_clip();
}

/// 两类菜单共用滚动提示，几何仅由原面板的偏移与范围推导。
pub(crate) fn paint_popup_scrollbar(
    ctx: &mut UIRenderContext,
    rect: Rect,
    offset: f32,
    maximum: f32,
    theme: &Theme,
) {
    if maximum <= 0.0 {
        return;
    }
    let track = (rect.height - 8.0).max(1.0);
    let thumb = (track * track / (track + maximum)).max(12.0).min(track);
    let y = rect.y + 4.0 + (track - thumb) * offset / maximum;
    ctx.fill_rounded_rect(
        Rect::new(rect.right() - 3.0, y, 2.0, thumb),
        2.0,
        thumb,
        1.0,
        theme.colors.text_quaternary,
    );
}
