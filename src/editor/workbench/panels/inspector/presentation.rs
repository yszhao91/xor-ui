//! Inspector选择摘要与原添加组件动作的呈现；没有新业务状态或按钮路由。
use super::*;
use xor_ui::general::{StyledIcon, StyledText};
use xor_ui::{SemanticIcon, StyleProps, TextBaseline};

pub(super) fn draw_header(
    ctx: &mut UIRenderContext,
    header: Rect,
    state: &EditorWorkbenchState,
    entity_label: &str,
    component_count: usize,
) {
    let colors = editor_colors(&ctx.theme);
    ctx.push_clip(header);
    let tool = state.tool_inspector.is_some();
    let selection_count = if tool {
        0
    } else {
        state.selected_entity_ids.len()
    };
    let icon = Rect::new(header.x + 4.0, header.y + 10.0, 36.0, 36.0);
    draw_panel_block(ctx, icon, 8.0, colors.muted_surface);
    ctx.draw_semantic_icon(
        if tool {
            SemanticIcon::Tools
        } else {
            SemanticIcon::Scene
        },
        crate::Point::new(icon.x + 9.0, icon.y + 9.0),
        18.0,
        colors.muted_text,
    );
    let title_rect = Rect::new(
        header.x + 52.0,
        header.y + 7.0,
        (header.width - 56.0).max(0.0),
        24.0,
    );
    bounded_label(
        ctx,
        title_rect,
        &selection_title(entity_label, selection_count),
        18.0,
        colors.text,
    );

    let components = t(if selection_count > 1 {
        "workbench.selection.shared"
    } else {
        "workbench.selection.components"
    })
    .replace("{count}", &component_count.to_string());
    // 多选摘要不能冒充主实体Tag；缺失Tag也不能凭空造一个Untagged值。
    let metadata = if selection_count == 1 {
        match selected_tag(state) {
            Some(tag) => format!("{tag}  ·  {components}"),
            None => components,
        }
    } else {
        components
    };
    let metadata_rect = Rect::new(title_rect.x, header.y + 34.0, title_rect.width, 18.0);
    bounded_label(ctx, metadata_rect, &metadata, 12.0, colors.muted_text);
    ctx.pop_clip();
}

pub(super) fn draw_component_action(ctx: &mut UIRenderContext, rect: Rect) {
    let colors = editor_colors(&ctx.theme);
    ctx.push_clip(rect);
    // 保留原真实命令与命中区域；中性次要动作不压过对象属性与视口主操作。
    draw_panel_block(ctx, rect, 5.0, colors.muted_surface);
    let mut icon = StyledIcon::new(SemanticIcon::Plus, 14.0)
        .position(rect.x + 12.0, rect.y + rect.height * 0.5 - 7.0)
        .style(StyleProps::new().size(14.0, 14.0).color(colors.muted_text));
    Component::render(&mut icon, ctx);
    let label_rect = Rect::new(
        rect.x + 34.0,
        rect.y,
        (rect.width - 46.0).max(0.0),
        rect.height,
    );
    bounded_label(
        ctx,
        label_rect,
        &t("editor.add_component"),
        13.0,
        colors.text,
    );
    ctx.pop_clip();
}

fn bounded_label(ctx: &mut UIRenderContext, rect: Rect, value: &str, size: f32, color: [f32; 4]) {
    let value = xor_ui::core::text_fit::fit_text(ctx, value, rect.width, size);
    let mut label = StyledText::new(value)
        .position(rect.x, rect.y)
        .baseline(TextBaseline::Middle)
        .style(
            StyleProps::new()
                .size(rect.width, rect.height)
                .font_size(size)
                .color(color),
        );
    Component::render(&mut label, ctx);
}

pub(super) fn selection_title(entity_label: &str, selection_count: usize) -> String {
    if selection_count > 1 {
        t("workbench.selection.multiple").replace("{count}", &selection_count.to_string())
    } else {
        entity_label.to_string()
    }
}

fn selected_tag(state: &EditorWorkbenchState) -> Option<String> {
    let tag = match state.selected_property("tag") {
        Some(PropertyGridValue::Select { selected, .. }) => selected,
        Some(PropertyGridValue::Text(value)) => value,
        _ => return None,
    };
    (!tag.trim().is_empty()).then(|| tag.clone())
}
