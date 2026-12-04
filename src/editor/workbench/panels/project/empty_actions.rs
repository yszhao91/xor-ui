//! 空资源区复用原宿主命令；按钮绘制与点击共享真实控件与几何。
use crate::core::component::Component;
use crate::core::{Rect, SemanticIcon, Transform2D, UIRenderContext};
use crate::general::{Button, ButtonConfig, ButtonVariant};
use crate::{StyleProps, t};

pub(in crate::editor::workbench) fn buttons(area: Rect) -> Vec<(&'static str, Button)> {
    if area.height < 94.0 || area.width < 136.0 {
        return Vec::new();
    }
    let count = if area.width >= 280.0 { 2 } else { 1 };
    let width = 128.0_f32.min(area.width - 8.0);
    let start = area.x + (area.width - (width * count as f32 + 8.0 * (count - 1) as f32)) / 2.0;
    [
        (
            "file/open_project",
            "editor.open_project",
            SemanticIcon::Open,
        ),
        (
            "assets/import_asset",
            "editor.import_asset",
            SemanticIcon::Import,
        ),
    ]
    .into_iter()
    .take(count)
    .enumerate()
    .map(|(index, (key, label, icon))| {
        let mut button = Button::new(
            ButtonConfig::new(t(label))
                .variant(ButtonVariant::Outlined)
                .semantic_icon(icon)
                .style(StyleProps::new().font_size(12.0).border_radius(5.0)),
        )
        .size(width, 30.0)
        .position(start + index as f32 * (width + 8.0), area.bottom() - 34.0);
        button.update_transform(&Transform2D::identity());
        (key, button)
    })
    .collect()
}

pub(super) fn render(
    ctx: &mut UIRenderContext,
    area: Rect,
    title: &str,
    hint: &str,
    actionable: bool,
) {
    let mut actions = if actionable {
        buttons(area)
    } else {
        Vec::new()
    };
    let description = Rect::new(
        area.x,
        area.y,
        area.width,
        (area.height - if actions.is_empty() { 0.0 } else { 44.0 }).max(0.0),
    );
    super::super::empty::render(
        ctx,
        description,
        if actionable {
            SemanticIcon::Folder
        } else {
            SemanticIcon::Search
        },
        title,
        hint,
    );
    ctx.push_clip(area);
    for (_, button) in &mut actions {
        Component::render(button, ctx);
    }
    ctx.pop_clip();
}
