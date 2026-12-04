//! 分节标题与移动/删除图标的原绘制和按钮布局。
use super::*;

pub(super) fn render_section_header(
    ctx: &mut UIRenderContext,
    rect: Rect,
    section: &PropertyGridSection,
    theme: &crate::core::Theme,
) {
    let mut background = StyledSurface::from_rect(rect).style(
        StyleProps::new()
            .size(rect.width, rect.height)
            .background(theme.colors.component)
            .border_radius(4.0),
    );
    Component::render(&mut background, ctx);

    let border = Rect::new(rect.x, rect.bottom() - 1.0, rect.width, 1.0);
    let mut border = StyledSurface::from_rect(border).style(
        StyleProps::new()
            .size(border.width, border.height)
            .background(theme.colors.border_secondary_structured),
    );
    Component::render(&mut border, ctx);

    if section.collapsible {
        let icon = if section.expanded {
            SemanticIcon::Expand
        } else {
            SemanticIcon::Collapse
        };
        let mut icon = StyledIcon::new(icon, 12.0)
            .position(rect.x + 8.0, rect.y + rect.height / 2.0 - 6.0)
            .style(
                StyleProps::new()
                    .size(12.0, 12.0)
                    .color(theme.colors.text_secondary),
            );
        Component::render(&mut icon, ctx);
    }

    let action_width = if section.reorderable || section.removable {
        72.0
    } else {
        0.0
    };
    let mut title_rect = content_rect(rect, 26.0, action_width + 8.0);
    if let Some(summary) = section_summary(section) {
        let summary_width = ctx.measure_text(&summary, 11.0) + 8.0;
        // 标题优先；只有宽面板余量足够才呈现派生摘要，绝不再增加一排指标。
        if title_rect.width - summary_width - 8.0 >= 160.0 {
            let summary_rect = Rect::new(
                title_rect.right() - summary_width,
                title_rect.y,
                summary_width,
                title_rect.height,
            );
            let mut label = StyledText::new(summary)
                .position(summary_rect.x, summary_rect.y)
                .baseline(TextBaseline::Middle)
                .style(
                    StyleProps::new()
                        .size(summary_rect.width, summary_rect.height)
                        .font_size(11.0)
                        .color(theme.colors.text_tertiary),
                );
            Component::render(&mut label, ctx);
            title_rect.width -= summary_width + 8.0;
        }
    }
    let title = crate::core::text_fit::fit_text(ctx, &section.title, title_rect.width, 14.0);
    let mut title = StyledText::new(title)
        .position(title_rect.x, title_rect.y)
        .align(TextAlign::Left)
        .baseline(TextBaseline::Middle)
        .style(
            StyleProps::new()
                .size(title_rect.width, title_rect.height)
                .color(theme.colors.text_primary)
                .font_size(14.0),
        );
    Component::render(&mut title, ctx);

    let (up_rect, down_rect, remove_rect) = section_action_rects(rect);
    if section.reorderable {
        render_action_icon(ctx, up_rect, SemanticIcon::ChevronUp, theme);
        render_action_icon(ctx, down_rect, SemanticIcon::ChevronDown, theme);
    }
    if section.removable {
        render_action_icon(ctx, remove_rect, SemanticIcon::Delete, theme);
    }
}

fn section_summary(section: &PropertyGridSection) -> Option<String> {
    if section.title.trim().is_empty() {
        return None;
    }
    if !section.expanded {
        Some(
            crate::core::t("workbench.inspector.properties")
                .replace("{count}", &section.items.len().to_string()),
        )
    } else {
        let modified = section
            .items
            .iter()
            .filter(|item| item.editor != PropertyEditorKind::Action && item.is_modified())
            .count();
        (modified > 0).then(|| {
            crate::core::t("workbench.inspector.overrides")
                .replace("{count}", &modified.to_string())
        })
    }
}

pub(super) fn render_action_icon(
    ctx: &mut UIRenderContext,
    rect: Rect,
    icon: SemanticIcon,
    theme: &crate::core::Theme,
) {
    let mut icon = StyledIcon::new(icon, 12.0)
        .position(
            rect.x + (rect.width - 12.0) / 2.0,
            rect.y + (rect.height - 12.0) / 2.0,
        )
        .style(
            StyleProps::new()
                .size(12.0, 12.0)
                .color(if icon == SemanticIcon::Reset {
                    theme.colors.primary
                } else {
                    theme.colors.text_tertiary
                }),
        );
    Component::render(&mut icon, ctx);
}

pub(super) fn section_action_rects(rect: Rect) -> (Rect, Rect, Rect) {
    let y = rect.y + (rect.height - 22.0) / 2.0;
    (
        Rect::new(rect.right() - 70.0, y, 22.0, 22.0),
        Rect::new(rect.right() - 46.0, y, 22.0, 22.0),
        Rect::new(rect.right() - 22.0, y, 22.0, 22.0),
    )
}
