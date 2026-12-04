//! 资产、文本和向量字段的原绘制及轴布局。
use super::*;

pub(super) fn render_asset_value(
    ctx: &mut UIRenderContext,
    field_rect: Rect,
    item: &PropertyGridItem,
    disabled: bool,
    _theme: &crate::core::Theme,
    preview: Option<&crate::AssetPreview>,
) {
    let PropertyGridValue::Asset(reference) = &item.value else {
        render_text_value(ctx, field_rect, item, disabled, _theme);
        return;
    };
    let mut field = crate::AssetField::new(reference.clone())
        .position(field_rect.x, field_rect.y)
        .size(field_rect.width, field_rect.height);
    field.disabled = disabled;
    field.preview = preview.cloned();
    Component::render(&mut field, ctx);
}

pub(super) fn render_text_value(
    ctx: &mut UIRenderContext,
    field_rect: Rect,
    item: &PropertyGridItem,
    disabled: bool,
    theme: &crate::core::Theme,
) {
    let color = if disabled {
        theme.colors.text_disabled
    } else {
        theme.colors.text_primary
    };
    let right = if item.editor_kind() == PropertyEditorKind::Select {
        24.0
    } else {
        8.0
    };
    let rect = content_rect(field_rect, 8.0, right);
    // 不按字符数截断属性数据；完整正文由所属控件裁剪，编辑仍保留全值。
    let mut text = StyledText::new(item.value.display_text())
        .position(rect.x, rect.y)
        .align(TextAlign::Left)
        .baseline(TextBaseline::Middle)
        .style(
            StyleProps::new()
                .size(rect.width, rect.height)
                .color(color)
                .font_size(13.0),
        );
    Component::render(&mut text, ctx);
}

pub(super) fn render_vector_value(
    ctx: &mut UIRenderContext,
    field_rect: Rect,
    item: &PropertyGridItem,
    disabled: bool,
    hidden_axis: Option<usize>,
    theme: &crate::core::Theme,
) {
    let PropertyGridValue::Vector(values) = &item.value else {
        render_text_value(ctx, field_rect, item, disabled, theme);
        return;
    };
    if values.is_empty() {
        render_text_value(ctx, field_rect, item, disabled, theme);
        return;
    }

    let value_color = if disabled {
        theme.colors.text_disabled
    } else {
        theme.colors.text_primary
    };
    let axes = vector_axis_rects(field_rect, values.len());
    for (index, axis_rect) in axes.into_iter().enumerate() {
        if index > 0 {
            let separator = Rect::new(
                axis_rect.x - 1.0,
                field_rect.y + 4.0,
                1.0,
                (field_rect.height - 8.0).max(0.0),
            );
            let mut separator = StyledSurface::from_rect(separator).style(
                StyleProps::new()
                    .size(separator.width, separator.height)
                    .background(theme.colors.border_secondary),
            );
            Component::render(&mut separator, ctx);
        }
        // XYZ颜色遵循主题调色板；文字标记同时保留，不仅用颜色区分轴。
        let axis_color = if disabled {
            theme.colors.text_disabled
        } else {
            match index {
                0 => theme.colors.red_active,
                1 => theme.colors.green_active,
                2 => theme.colors.primary,
                _ => theme.colors.text_secondary,
            }
        };
        let axis = vector_axis_label(index);
        let (label_rect, text_rect) = axis_text_rects(axis_rect);
        let mut axis_label = StyledText::new(axis)
            .position(label_rect.x, label_rect.y)
            .align(TextAlign::Left)
            .baseline(TextBaseline::Middle)
            .style(
                StyleProps::new()
                    .size(label_rect.width, label_rect.height)
                    .color(axis_color)
                    .font_size(12.0),
            );
        Component::render(&mut axis_label, ctx);

        if hidden_axis == Some(index) {
            continue;
        }
        // 窄栏显式省略，而非把截断的数字当成完整值；编辑保留原精度与光标滚动。
        let value = crate::core::text_fit::fit_text(
            ctx,
            &format_number(values[index]),
            text_rect.width,
            13.0,
        );
        let mut value = StyledText::new(value)
            .position(text_rect.x, text_rect.y)
            .align(TextAlign::Left)
            .baseline(TextBaseline::Middle)
            .style(
                StyleProps::new()
                    .size(text_rect.width, text_rect.height)
                    .color(value_color)
                    .font_size(13.0),
            );
        Component::render(&mut value, ctx);
    }
}

pub(super) fn vector_axis_label(index: usize) -> &'static str {
    match index {
        0 => "X",
        1 => "Y",
        2 => "Z",
        3 => "W",
        _ => "",
    }
}
