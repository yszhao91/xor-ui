//! Explorer和目录资源页的共享呈现；两种视图只改变浏览方式。
use super::*;
use crate::editor::workbench::panels::drawing::{draw_label, draw_panel_block};
use crate::editor::workbench::state::EditorWorkbenchState;
use crate::editor::workbench::theme::editor_colors;
pub(in crate::editor::workbench) fn body_rect(rect: Rect, resources: bool) -> Rect {
    if !resources {
        return chrome::root_body(rect, &chrome::ExplorerChrome::default());
    }
    let width = (rect.width - 12.0).max(0.0);
    Rect::new(
        rect.x + 6.0,
        rect.y + 36.0,
        width,
        (rect.height - if resources { 130.0 } else { 42.0 }).max(0.0),
    )
}
pub(super) fn footer_buttons(rect: Rect) -> (Rect, Rect) {
    (
        Rect::new(rect.x + 14.0, rect.bottom() - 43.0, 70.0, 24.0),
        Rect::new(rect.x + 88.0, rect.bottom() - 43.0, 70.0, 24.0),
    )
}
pub(in crate::editor::workbench) fn render(
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &mut EditorWorkbenchState,
    resources: bool,
) {
    let colors = editor_colors(&ctx.theme);
    let title = if resources {
        format!(
            "{} / {}",
            state.project_browser.name, state.project_browser.current
        )
    } else {
        state.project_browser.name.clone()
    };
    if resources {
        draw_label(ctx, &title, rect.x + 10.0, rect.y + 16.0, 12.0, colors.text);
    }
    let body = if resources {
        body_rect(rect, true)
    } else {
        chrome::root_body(rect, &state.project_browser.chrome)
    };
    if resources {
        super::grid::render(ctx, body, state);
    } else if !state.project_browser.chrome.root_collapsed {
        let tree = &mut state.project_browser.explorer;
        tree.set_hovered_key(state.project_browser.hovered.clone());
        tree.size = (body.width, body.height);
        tree.transform_mut().set_position(body.x, body.y);
        tree.update_transform(&Transform2D::identity());
        tree.render(ctx);
        super::inline_edit::geometry::render(ctx, &mut state.project_browser, body);
    }
    if !resources {
        super::chrome_render::render(ctx, rect, &state.project_browser);
    }
    let browser = &mut state.project_browser;
    if resources {
        let footer = Rect::new(
            rect.x + 6.0,
            rect.bottom() - 84.0,
            (rect.width - 12.0).max(0.0),
            78.0,
        );
        draw_panel_block(ctx, footer, 0.0, colors.muted_surface);
        let detail = browser
            .action_hover
            .as_deref()
            .map(action_label)
            .map(str::to_owned)
            .unwrap_or_else(|| {
                browser
                    .selected
                    .as_ref()
                    .and_then(|path| super::tree::entry(browser, path))
                    .map(|e| format!("{}  ·  {} B", e.path, e.byte_len))
                    .unwrap_or_else(|| t("editor.project.open_file"))
            });
        draw_label(
            ctx,
            &detail,
            footer.x + 8.0,
            footer.y + 5.0,
            12.0,
            colors.subtle_text,
        );
        for (bounds, key, icon) in resource_actions(rect) {
            if browser.action_hover.as_deref() == Some(key) {
                draw_panel_block(ctx, bounds, 2.0, colors.hover_surface);
            }
            let mut view = crate::general::StyledIcon::new(icon, 16.0)
                .position(bounds.x + 5.0, bounds.y + 4.0);
            view.render(ctx);
        }
        let (up, refresh) = footer_buttons(rect);
        for (button, label) in [
            (up, format!("← {}", t("editor.project.up"))),
            (refresh, format!("↻ {}", t("editor.project.refresh"))),
        ] {
            draw_label(ctx, &label, button.x, button.y + 14.0, 12.0, colors.accent);
        }
    }
    if let Some(error) = &browser.error {
        draw_label(
            ctx,
            error,
            rect.x + 10.0,
            rect.bottom() - 10.0,
            11.0,
            colors.text,
        );
    }
}
pub(in crate::editor::workbench) fn overview(
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &EditorWorkbenchState,
) {
    let colors = editor_colors(&ctx.theme);
    draw_label(
        ctx,
        &state.project_browser.name,
        rect.x + 32.0,
        rect.y + 50.0,
        22.0,
        colors.text,
    );
    draw_label(
        ctx,
        &t("editor.project.open_file"),
        rect.x + 32.0,
        rect.y + 87.0,
        13.0,
        colors.subtle_text,
    );
    draw_label(
        ctx,
        &t("editor.project.resources"),
        rect.x + 32.0,
        rect.y + 133.0,
        13.0,
        colors.accent,
    );
}

pub(super) fn resource_actions(rect: Rect) -> Vec<(Rect, &'static str, crate::SemanticIcon)> {
    use crate::SemanticIcon::*;
    [
        ("project/new_file", NewFile),
        ("project/new_markdown", Manual),
        ("project/new_folder", FolderPlus),
        ("project/copy", Copy),
        ("project/delete", Delete),
        ("project/dock", Console),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (command, icon))| {
        (
            Rect::new(
                rect.x + 8.0 + i as f32 * 28.0,
                rect.bottom() - 74.0,
                26.0,
                24.0,
            ),
            command,
            icon,
        )
    })
    .collect()
}

fn action_label(key: &str) -> &str {
    match key {
        "project/new_file" => "新建文件（包含后缀）",
        "project/new_markdown" => "新建Markdown文档",
        "project/new_folder" => "新建子目录",
        "project/copy" => "复制条目（Ctrl+C）",
        "project/delete" => "移入项目回收区（Delete）",
        "project/dock" => "移动到 Sidebar / 底部 Panel",
        _ => "",
    }
}
