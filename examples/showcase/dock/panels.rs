//! 原所有者的panels职责；复用同一模型和执行合同。
use super::*;

pub(super) fn render_review_panel(panel_id: &str, rect: Rect, ctx: &mut UIRenderContext) {
    match panel_id {
        "hierarchy" => render_hierarchy_panel(rect, ctx),
        "inspector" => render_inspector_panel(rect, ctx),
        "game" => render_viewport_panel(rect, ctx, "RUNTIME", "Game preview - 60 FPS"),
        _ => render_viewport_panel(rect, ctx, "VIEWPORT", "Scene - Perspective"),
    }
}

pub(super) fn render_hierarchy_panel(rect: Rect, ctx: &mut UIRenderContext) {
    ctx.fill_rounded_rect(
        rect,
        rect.width,
        rect.height,
        6.0,
        ctx.theme.colors.bg_container,
    );
    draw_panel_heading(ctx, rect, "SCENE", "SampleScene", [0.18, 0.49, 0.96, 1.0]);

    for (index, (indent, label)) in [
        (0.0, "WorldRoot"),
        (14.0, "Main Camera"),
        (14.0, "Directional Light"),
        (14.0, "Player"),
        (28.0, "Character Body"),
        (28.0, "Weapon Socket"),
    ]
    .into_iter()
    .enumerate()
    {
        let row = Rect::new(
            rect.x + 8.0,
            rect.y + 66.0 + index as f32 * 30.0,
            (rect.width - 16.0).max(0.0),
            28.0,
        );
        if label == "Player" {
            ctx.fill_rounded_rect(row, row.width, row.height, 4.0, ctx.theme.colors.primary_bg);
        }
        let label = compact_panel_text(label, row.width - indent - 22.0);
        ctx.draw_text(
            &label,
            Point::new(row.x + 10.0 + indent, row.y + row.height / 2.0),
            TextAlign::Left,
            TextBaseline::Middle,
            ctx.theme.colors.text_primary,
            12.0,
        );
    }
}

pub(super) fn render_inspector_panel(rect: Rect, ctx: &mut UIRenderContext) {
    ctx.fill_rounded_rect(
        rect,
        rect.width,
        rect.height,
        6.0,
        ctx.theme.colors.bg_container,
    );
    draw_panel_heading(
        ctx,
        rect,
        "SELECTION",
        "Player - 6 components",
        [0.56, 0.35, 0.94, 1.0],
    );

    for (index, (label, value)) in [
        ("Position", "12, 1.5, -4"),
        ("Rotation", "0, 90, 0"),
        ("Scale", "1, 1, 1"),
        ("Tag", "PlayerControlled"),
    ]
    .into_iter()
    .enumerate()
    {
        let row = Rect::new(
            rect.x + 10.0,
            rect.y + 72.0 + index as f32 * 38.0,
            (rect.width - 20.0).max(0.0),
            32.0,
        );
        ctx.fill_rounded_rect(
            row,
            row.width,
            row.height,
            4.0,
            ctx.theme.colors.bg_elevated,
        );
        ctx.draw_text(
            label,
            Point::new(row.x + 8.0, row.y + row.height / 2.0),
            TextAlign::Left,
            TextBaseline::Middle,
            ctx.theme.colors.text_secondary,
            10.0,
        );
        let value = compact_panel_text(value, row.width * 0.52);
        ctx.draw_text(
            &value,
            Point::new(row.x + row.width * 0.44, row.y + row.height / 2.0),
            TextAlign::Left,
            TextBaseline::Middle,
            ctx.theme.colors.text_primary,
            10.0,
        );
    }
}

pub(super) fn render_viewport_panel(
    rect: Rect,
    ctx: &mut UIRenderContext,
    eyebrow: &str,
    title: &str,
) {
    ctx.fill_rounded_rect(rect, rect.width, rect.height, 6.0, [0.11, 0.14, 0.19, 1.0]);
    for index in 1..10 {
        let x = rect.x + rect.width * index as f32 / 10.0;
        ctx.fill_rounded_rect(
            Rect::new(x, rect.y, 1.0, rect.height),
            1.0,
            rect.height,
            0.0,
            [0.28, 0.34, 0.43, 0.38],
        );
    }
    for index in 1..8 {
        let y = rect.y + rect.height * index as f32 / 8.0;
        ctx.fill_rounded_rect(
            Rect::new(rect.x, y, rect.width, 1.0),
            rect.width,
            1.0,
            0.0,
            [0.28, 0.34, 0.43, 0.38],
        );
    }
    let selection = Rect::new(
        rect.x + rect.width * 0.32,
        rect.y + rect.height * 0.36,
        (rect.width * 0.34).max(42.0),
        (rect.height * 0.24).max(34.0),
    );
    ctx.stroke_rounded_rect(selection, 6.0, 2.0, [0.28, 0.63, 1.0, 1.0], None);
    ctx.fill_rounded_rect(
        Rect::new(rect.x, rect.y + 8.0, 4.0, (rect.height - 16.0).max(0.0)),
        4.0,
        (rect.height - 16.0).max(0.0),
        2.0,
        [0.10, 0.54, 0.86, 1.0],
    );
    ctx.draw_text(
        eyebrow,
        Point::new(rect.x + 16.0, rect.y + 22.0),
        TextAlign::Left,
        TextBaseline::Middle,
        [0.67, 0.75, 0.86, 1.0],
        10.0,
    );
    let title = compact_panel_text(title, rect.width - 32.0);
    ctx.draw_text(
        &title,
        Point::new(rect.x + 16.0, rect.y + 48.0),
        TextAlign::Left,
        TextBaseline::Middle,
        [0.93, 0.96, 1.0, 1.0],
        13.0,
    );
}

pub(super) fn draw_panel_heading(
    ctx: &mut UIRenderContext,
    rect: Rect,
    eyebrow: &str,
    title: &str,
    accent: [f32; 4],
) {
    ctx.fill_rounded_rect(
        Rect::new(rect.x, rect.y + 8.0, 4.0, (rect.height - 16.0).max(0.0)),
        4.0,
        (rect.height - 16.0).max(0.0),
        2.0,
        accent,
    );
    ctx.draw_text(
        eyebrow,
        Point::new(rect.x + 16.0, rect.y + 22.0),
        TextAlign::Left,
        TextBaseline::Middle,
        ctx.theme.colors.text_tertiary,
        10.0,
    );
    let title = compact_panel_text(title, rect.width - 32.0);
    ctx.draw_text(
        &title,
        Point::new(rect.x + 16.0, rect.y + 48.0),
        TextAlign::Left,
        TextBaseline::Middle,
        ctx.theme.colors.text_primary,
        13.0,
    );
}

pub(super) fn compact_panel_text(value: &str, width: f32) -> String {
    let capacity = (width / 7.0).floor().max(4.0) as usize;
    if value.chars().count() <= capacity {
        return value.to_string();
    }
    let mut text = value
        .chars()
        .take(capacity.saturating_sub(3))
        .collect::<String>();
    text.push_str("...");
    text
}
