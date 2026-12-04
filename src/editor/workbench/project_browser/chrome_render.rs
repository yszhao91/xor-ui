//! VS Code式分节标题与悬浮操作；图标直接复用内置Codicons。
use super::chrome::{ChromeHit, sections};
use super::*;
use crate::{TextAlign, TextBaseline};
pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, browser: &ProjectBrowserState) {
    let colors = theme::editor_colors(&ctx.theme);
    for (index, (header, body)) in sections(rect, &browser.chrome).into_iter().enumerate() {
        ctx.push_clip(header);
        let collapsed = if index == 0 {
            browser.chrome.root_collapsed
        } else {
            browser.chrome.views[index - 1].collapsed
        };
        let title = if index == 0 {
            browser.name.clone()
        } else {
            browser.chrome.views[index - 1].title.clone()
        };
        let hovered = browser.chrome.hovered == Some(ChromeHit::Section(index));
        if hovered {
            ctx.fill_rounded_rect(
                header,
                header.width,
                header.height,
                0.0,
                colors.hover_surface,
            );
        }
        ctx.draw_line(
            Point::new(header.x, header.y),
            Point::new(header.right(), header.y),
            1.0,
            colors.border,
        );
        ctx.draw_icon_key(
            if collapsed {
                "codicon:chevron-right"
            } else {
                "codicon:chevron-down"
            },
            Point::new(header.x + 2.0, header.y + 3.0),
            16.0,
            colors.text,
        );
        let show_actions = index == 0
            && (browser.chrome.hovered.is_some() || browser.focus.as_deref() == Some("explorer"));
        let action_area = if show_actions {
            chrome::actions(header)
                .iter()
                .map(|(r, _, _, _)| r.x)
                .reduce(f32::min)
                .unwrap_or(header.right())
        } else {
            header.right()
        };
        let title = crate::core::text_fit::fit_text(
            ctx,
            &title.to_uppercase(),
            (action_area - header.x - 24.0).max(0.0),
            11.0,
        );
        ctx.draw_text(
            &title,
            Point::new(header.x + 22.0, header.y + header.height * 0.5),
            TextAlign::Left,
            TextBaseline::Middle,
            colors.text,
            11.0,
        );
        if show_actions {
            for (bounds, key, icon, _) in chrome::actions(header) {
                if browser.chrome.hovered == Some(ChromeHit::Action(key)) {
                    ctx.fill_rounded_rect(
                        bounds,
                        bounds.width,
                        bounds.height,
                        3.0,
                        colors.hover_surface,
                    );
                }
                ctx.draw_icon_key(
                    &format!("codicon:{icon}"),
                    Point::new(bounds.x + 3.0, bounds.y + 3.0),
                    16.0,
                    colors.text,
                );
            }
        }
        if browser.chrome.focused == Some(index) && browser.focus.as_deref() == Some("explorer") {
            ctx.stroke_rounded_rect(header, 0.0, 1.0, colors.accent, None);
        }
        ctx.pop_clip();
        if index > 0 && body.height > 0.0 {
            ctx.push_clip(body);
            let view = &browser.chrome.views[index - 1];
            let fallback = t("vscode.no_view_content");
            let rows = if view.rows.is_empty() {
                vec![fallback.as_str()]
            } else {
                view.rows.iter().map(String::as_str).collect()
            };
            for (row, label) in rows.into_iter().enumerate() {
                ctx.draw_text(
                    label,
                    Point::new(body.x + 22.0, body.y + 15.0 + row as f32 * 22.0),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    colors.subtle_text,
                    12.0,
                );
            }
            ctx.pop_clip();
        }
    }
    if let Some(ChromeHit::Action(key)) = browser.chrome.hovered {
        let header = sections(rect, &browser.chrome)[0].0;
        if let Some((bounds, _, _, label)) = chrome::actions(header)
            .into_iter()
            .find(|(_, k, _, _)| *k == key)
        {
            let mut tip = crate::Tooltip::new("", t(label))
                .show_trigger(false)
                .placement(crate::TooltipPlacement::Bottom)
                .position(bounds.x + bounds.width * 0.5, bounds.bottom() + 4.0);
            tip.set_open(true);
            tip.render(ctx);
        }
    }
}
