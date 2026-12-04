//! 工作台选择弹窗渲染。

use xor_ui::StyleProps;
use xor_ui::core::{Point, TextAlign, TextBaseline, UIRenderContext};
use xor_ui::general::{StyledSurface, StyledText};

use super::*;

pub(super) fn render_picker(picker: &mut WorkbenchPicker, ctx: &mut UIRenderContext) {
    let theme = ctx.theme.clone();
    let backdrop = Rect::new(0.0, 0.0, picker.size.0, picker.size.1);
    let mut backdrop = StyledSurface::from_rect(backdrop).style(
        StyleProps::new()
            .size(backdrop.width, backdrop.height)
            .background([0.02, 0.03, 0.05, 0.52]),
    );
    Component::render(&mut backdrop, ctx);

    let dialog = picker.dialog_rect();
    let mut surface = StyledSurface::from_rect(dialog).style(
        StyleProps::new()
            .size(dialog.width, dialog.height)
            .background(theme.colors.bg_container)
            .border_radius(10.0)
            .border_width(1.0)
            .border_color(theme.colors.border),
    );
    Component::render(&mut surface, ctx);
    let mut title = StyledText::new(&picker.title)
        .position(dialog.x + 20.0, dialog.y + 28.0)
        .align(TextAlign::Left)
        .baseline(TextBaseline::Middle)
        .style(
            StyleProps::new()
                .color(theme.colors.text_primary)
                .font_size(16.0),
        );
    Component::render(&mut title, ctx);
    Component::render(&mut picker.search, ctx);

    ctx.push_clip(picker.list_rect());
    for (visible_index, (item_index, rect)) in picker.row_rects().into_iter().enumerate() {
        let Some(item) = picker.items.get(item_index) else {
            continue;
        };
        if picker.selected == picker.scroll_row + visible_index {
            let mut selected = StyledSurface::from_rect(rect).style(
                StyleProps::new()
                    .size(rect.width, rect.height)
                    .background(theme.colors.component_active)
                    .border_radius(6.0),
            );
            Component::render(&mut selected, ctx);
        }
        draw_picker_text(
            ctx,
            &item.label,
            Point::new(rect.x + 12.0, rect.y + 16.0),
            13.0,
            theme.colors.text_primary,
        );
        draw_picker_text(
            ctx,
            &format!("{} · {}", item.category, item.description),
            Point::new(rect.x + 12.0, rect.y + 36.0),
            10.5,
            theme.colors.text_tertiary,
        );
    }

    ctx.pop_clip();
    crate::data_display::collection_scroll::CollectionScrollbar::paint(
        ctx,
        picker.scrollbar_metrics(),
    );
    let (cancel, confirm) = picker.action_rects();
    draw_picker_button(ctx, cancel, &t("common.cancel"), false);
    let confirm_label = match picker.kind {
        WorkbenchPickerKind::AddComponent => t("editor.add_component"),
        WorkbenchPickerKind::CreateObject => t("editor.create"),
    };
    draw_picker_button(ctx, confirm, &confirm_label, true);
}

fn draw_picker_text(
    ctx: &mut UIRenderContext,
    text: &str,
    point: Point,
    size: f32,
    color: [f32; 4],
) {
    let mut text = StyledText::new(text)
        .position(point.x, point.y)
        .align(TextAlign::Left)
        .baseline(TextBaseline::Middle)
        .style(StyleProps::new().color(color).font_size(size));
    Component::render(&mut text, ctx);
}

fn draw_picker_button(ctx: &mut UIRenderContext, rect: Rect, label: &str, primary: bool) {
    let color = if primary {
        ctx.theme.colors.primary
    } else {
        ctx.theme.colors.bg_elevated
    };
    ctx.fill_rounded_rect(rect, rect.width, rect.height, 5.0, color);
    ctx.stroke_rounded_rect(rect, 5.0, 1.0, ctx.theme.colors.border, None);
    ctx.draw_text(
        label,
        Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
        TextAlign::Center,
        TextBaseline::Middle,
        if primary {
            ctx.theme.colors.text_on_primary
        } else {
            ctx.theme.colors.text_primary
        },
        12.0,
    );
}
