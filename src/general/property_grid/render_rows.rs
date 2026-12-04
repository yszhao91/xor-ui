//! 属性行、复选框和颜色字段的原被动绘制。
use super::*;

pub(super) fn render_property_row(
    ctx: &mut UIRenderContext,
    row: PropertyGridRow,
    item: &PropertyGridItem,
    state: PropertyRowRenderState,
    theme: &crate::core::Theme,
    preview: Option<&crate::AssetPreview>,
) {
    let rect = row.rect;
    let label_rect = row.label_rect.expect("属性行有标签区域");
    let field_rect = row.field_rect.expect("属性行有字段区域");
    if state.hovered {
        let mut hover = StyledSurface::from_rect(rect).style(
            StyleProps::new()
                .size(rect.width, rect.height)
                .background(theme.colors.component_hover),
        );
        Component::render(&mut hover, ctx);
    }

    let disabled = item.disabled;
    let read_only = item.read_only || item.editor_kind() == PropertyEditorKind::Readonly;
    let text_color = if disabled {
        theme.colors.text_disabled
    } else if state.active {
        theme.colors.text_primary
    } else {
        theme.colors.text_secondary
    };
    let plain = read_only && !matches!(&item.value, PropertyGridValue::Asset(_))
        || item.editor_kind() == PropertyEditorKind::Checkbox;
    let field_bg = if plain {
        theme.colors.transparent
    } else if disabled || read_only {
        theme.colors.bg_container
    } else {
        theme.colors.bg_elevated
    };
    let field_border = if state.active && !disabled {
        theme.colors.primary
    } else {
        theme.colors.border_secondary
    };

    let label_rect = content_rect(label_rect, 8.0, 6.0);
    let label = crate::core::text_fit::fit_text(ctx, &item.label, label_rect.width, 13.0);
    let mut label = StyledText::new(label)
        .position(label_rect.x, label_rect.y)
        .align(TextAlign::Left)
        .baseline(TextBaseline::Middle)
        .style(
            StyleProps::new()
                .size(label_rect.width, label_rect.height)
                .color(text_color)
                .font_size(13.0),
        );
    Component::render(&mut label, ctx);

    let mut field = StyledSurface::from_rect(field_rect).style(
        StyleProps::new()
            .size(field_rect.width, field_rect.height)
            .background(field_bg)
            .border_radius(4.0)
            .border_width(if plain && !state.active { 0.0 } else { 1.0 })
            .border_color(field_border),
    );
    Component::render(&mut field, ctx);

    let modified = item.editor != PropertyEditorKind::Action && item.is_modified();
    let value_rect = value_rect(field_rect, item);
    // 总字段边界隔开重置区；正文控件和每个轴再拥有各自的独立裁剪。
    ctx.push_clip(value_rect);

    if item.editor == PropertyEditorKind::Action {
        render_action_button(
            ctx,
            value_rect,
            item,
            state.hovered,
            state.active,
            state.pressed,
            theme,
        );
    } else {
        match (item.editor_kind(), state.passive_value_mask) {
            (_, PassiveValueMask::EntireField) => {}
            (PropertyEditorKind::Checkbox, _) => {
                render_checkbox_value(ctx, value_rect, item, theme);
            }
            (PropertyEditorKind::Color, _) => {
                render_color_value(ctx, value_rect, item, theme);
            }
            (PropertyEditorKind::Vector, mask) => {
                let hidden_axis = match mask {
                    PassiveValueMask::VectorAxis(axis) => Some(axis),
                    PassiveValueMask::None | PassiveValueMask::EntireField => None,
                };
                render_vector_value(ctx, value_rect, item, disabled, hidden_axis, theme);
            }
            (PropertyEditorKind::Asset, _) => {
                render_asset_value(ctx, value_rect, item, disabled || read_only, theme, preview);
            }
            (PropertyEditorKind::Readonly, _)
                if matches!(&item.value, PropertyGridValue::Asset(_)) =>
            {
                // 只读锁的是作者事务，不应把资源的真实图像退化成一段文字。
                render_asset_value(ctx, value_rect, item, true, theme, preview);
            }
            (PropertyEditorKind::Select, _) => {
                render_text_value(ctx, value_rect, item, disabled, theme);
                let mut icon = StyledIcon::new(SemanticIcon::ChevronDown, 10.0)
                    .position(
                        value_rect.right() - 18.0,
                        value_rect.y + value_rect.height / 2.0 - 5.0,
                    )
                    .style(StyleProps::new().size(10.0, 10.0).color(if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_tertiary
                    }));
                Component::render(&mut icon, ctx);
            }
            (_, _) => render_text_value(ctx, value_rect, item, disabled, theme),
        }
    }

    ctx.pop_clip();
    if modified {
        let reset_rect = Rect::new(
            field_rect.right() - 24.0,
            field_rect.y + 2.0,
            22.0,
            (field_rect.height - 4.0).max(1.0),
        );
        render_action_icon(ctx, reset_rect, SemanticIcon::Reset, theme);
    }
}

pub(super) fn render_checkbox_value(
    ctx: &mut UIRenderContext,
    field_rect: Rect,
    item: &PropertyGridItem,
    theme: &crate::core::Theme,
) {
    let checked = matches!(item.value, PropertyGridValue::Bool(true));
    let box_rect = Rect::new(
        field_rect.x + 8.0,
        field_rect.y + field_rect.height / 2.0 - 7.0,
        14.0,
        14.0,
    );
    let disabled = item.disabled || item.read_only;
    let fill = if checked && !disabled {
        theme.colors.primary
    } else if disabled {
        theme.colors.bg_elevated
    } else {
        theme.colors.bg_container
    };
    let border = if checked && !disabled {
        theme.colors.primary
    } else {
        theme.colors.border
    };

    let mut checkbox = StyledSurface::from_rect(box_rect).style(
        StyleProps::new()
            .size(box_rect.width, box_rect.height)
            .background(fill)
            .border_radius(3.0)
            .border_width(1.0)
            .border_color(border),
    );
    Component::render(&mut checkbox, ctx);

    if checked {
        let mark_color = if disabled {
            theme.colors.text_disabled
        } else {
            [1.0, 1.0, 1.0, 1.0]
        };
        let mut mark = StyledIcon::new(SemanticIcon::Confirm, 10.0)
            .position(box_rect.x + 2.0, box_rect.y + 2.0)
            .style(StyleProps::new().size(10.0, 10.0).color(mark_color));
        Component::render(&mut mark, ctx);
    }
}

pub(super) fn render_color_value(
    ctx: &mut UIRenderContext,
    field_rect: Rect,
    item: &PropertyGridItem,
    theme: &crate::core::Theme,
) {
    let swatch = Rect::new(
        field_rect.x + 8.0,
        field_rect.y + 5.0,
        36.0,
        field_rect.height - 10.0,
    );
    let color = super::color::value_color(&item.value).unwrap_or(theme.colors.bg_elevated);
    let mut swatch = StyledSurface::from_rect(swatch).style(
        StyleProps::new()
            .size(swatch.width, swatch.height)
            .background(color)
            .border_radius(3.0)
            .border_width(1.0)
            .border_color(theme.colors.border),
    );
    Component::render(&mut swatch, ctx);
    render_text_value(
        ctx,
        Rect::new(
            field_rect.x + 50.0,
            field_rect.y,
            field_rect.width - 50.0,
            field_rect.height,
        ),
        item,
        item.disabled,
        theme,
    );
}
