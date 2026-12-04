//! 设置页只读呈现；导航与编辑事件归原窗口。
use super::settings_chrome::{json_button, reload_button};
use super::*;
use crate::{Point, TextAlign, TextBaseline};
pub(super) fn render(window: &mut EditorSettingsWindow, ctx: &mut UIRenderContext) {
    let bounds = window.local_bounds();
    ctx.fill_rounded_rect(
        bounds,
        bounds.width,
        bounds.height,
        0.,
        ctx.theme.colors.bg_container,
    );
    ctx.draw_text(
        &window.title(),
        Point::new(24., 27.),
        TextAlign::Left,
        TextBaseline::Middle,
        ctx.theme.colors.text_primary,
        19.,
    );
    let scope = t(if window.model.kind == EditorSettingKind::Editor {
        "vscode.settings_user"
    } else {
        "vscode.settings_workspace"
    });
    ctx.draw_text(
        &scope,
        Point::new(24., 54.),
        TextAlign::Left,
        TextBaseline::Middle,
        ctx.theme.colors.text_primary,
        13.,
    );
    ctx.draw_line(
        Point::new(24., 65.),
        Point::new(92., 65.),
        2.,
        ctx.theme.colors.primary,
    );
    for (key, rect, icon) in [
        ("json", json_button(bounds.width), "json"),
        ("reload", reload_button(bounds.width), "refresh"),
    ] {
        if window.chrome.hovered == Some(key) {
            ctx.fill_rounded_rect(
                rect,
                rect.width,
                rect.height,
                3.,
                ctx.theme.colors.component_hover,
            );
        }
        ctx.draw_icon_key(
            &format!("codicon:{icon}"),
            Point::new(rect.x + 7., rect.y + 6.),
            16.,
            ctx.theme.colors.text_secondary,
        );
    }
    if let Some(input) = &mut window.chrome.json {
        input.render(ctx);
    } else {
        let area = window.categories_rect();
        ctx.push_clip(area);
        let category = window.inspector.settings_category();
        for (index, (key, label)) in std::iter::once((None, t("vscode.settings_all")))
            .chain(
                window
                    .model
                    .sections
                    .iter()
                    .map(|section| (Some(section.key.clone()), section.label.clone())),
            )
            .enumerate()
        {
            let row = Rect::new(
                area.x,
                area.y + index as f32 * 26. - window.chrome.category_scroll,
                area.width,
                26.,
            );
            if key == category {
                ctx.fill_rounded_rect(row, row.width, row.height, 0., ctx.theme.colors.primary_bg);
            }
            let label =
                crate::core::text_fit::fit_text(ctx, &label, (row.width - 16.).max(0.), 13.);
            ctx.draw_text(
                &label,
                Point::new(row.x + 8., row.y + 13.),
                TextAlign::Left,
                TextBaseline::Middle,
                ctx.theme.colors.text_primary,
                13.,
            );
        }
        ctx.pop_clip();
        window.inspector.render(ctx);
        window.render_secret(ctx);
        window.render_leading_choice(ctx);
    }
    window.actions.render(ctx);
    if let Some(error) = &window.feedback {
        ctx.draw_text(
            error,
            Point::new(20., bounds.height - 77.),
            TextAlign::Left,
            TextBaseline::Middle,
            ctx.theme.colors.error,
            12.,
        );
    }
    if let Some(key) = window.chrome.hovered {
        let rect = if key == "json" {
            json_button(bounds.width)
        } else {
            reload_button(bounds.width)
        };
        let mut tip = crate::Tooltip::new(
            "",
            t(if key == "json" {
                "vscode.settings_json"
            } else {
                "vscode.settings_reload"
            }),
        )
        .show_trigger(false)
        .placement(crate::TooltipPlacement::Bottom)
        .position(rect.x, rect.bottom() + 4.);
        tip.set_open(true);
        tip.render(ctx);
    }
}
