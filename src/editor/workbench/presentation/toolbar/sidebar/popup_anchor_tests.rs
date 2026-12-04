//! 两个原Sidebar消费者必须以真实控件Rect锚放置提示，不借默认112×32触发面。
use super::*;
use crate::UiRuntime;

#[derive(Debug, PartialEq, Eq)]
struct OriginalAuthor {
    id: String,
    value: String,
    saved: String,
    generation: u64,
    selection: Option<(usize, usize)>,
    caret: usize,
    undo: bool,
    redo: bool,
    preedit: bool,
}

fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn author(runtime: &mut UiRuntime) -> OriginalAuthor {
    wb(runtime).read_state(|state| {
        let document = &state.text_documents["README.md"];
        let input = &document.input;
        OriginalAuthor {
            id: input.id().to_string(),
            value: input.value().to_string(),
            saved: document.saved.clone(),
            generation: input.content_generation(),
            selection: input.selection(),
            caret: input.caret_grapheme_index(),
            undo: input.can_undo_text(),
            redo: input.can_redo_text(),
            preedit: input.has_ime_preedit(),
        }
    })
}

fn exercise(function_tabs: bool) {
    for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        for scale in [1.0, 2.0] {
            for (dx, dy) in [(0.0, 0.0), (137.0, 91.0)] {
                let profile = if function_tabs {
                    EditorWorkbenchProfile {
                        compact_shell: true,
                        sidebar_panel_keys: &["hierarchy"],
                        layout: EditorWorkbenchLayoutProfile {
                            sidebar_function_tabs: true,
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                } else {
                    EditorWorkbenchProfile {
                        sidebar_toolbar_keys: &["select"],
                        ..Default::default()
                    }
                };
                let mut root = EditorWorkbench::new_with_profile(1440., 900., profile);
                root.transform.set_position(dx, dy);
                root.update_transform(&Transform2D::identity());
                root.open_text_document("README.md", "# 原提示锚点作者\n".into());
                root.layout();
                let mut runtime = UiRuntime::new(root);
                let mut ctx = UIRenderContext::new_headless_with_scale_factor(
                    1800,
                    1200,
                    scale,
                    theme.clone(),
                );
                runtime.render(&mut ctx);
                let target = if function_tabs {
                    wb(&mut runtime)
                        .sidebar_tabs
                        .item_rect("sidebar/panel/hierarchy")
                        .expect("原功能Rail实际条目")
                } else {
                    let root = wb(&mut runtime);
                    let rect = root.sidebar_toolbar.item_rect("select").unwrap();
                    root.sidebar_toolbar.transform.local_rect_to_world(rect)
                };
                assert!(target.width > 0.0 && target.height > 0.0);
                let before = author(&mut runtime);
                let focused = runtime.focused();
                let outcome = runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
                    target.x + target.width * 0.5,
                    target.y + target.height * 0.5,
                )));
                assert!(outcome.application_actions.is_empty());
                assert!(outcome.clipboard_commands.is_empty());
                assert!(wb(&mut runtime).take_host_commands().is_empty());
                assert_eq!(runtime.focused(), focused);
                ctx.clear();
                // 原Workbench render在本地内容外层建立此平移；此处只隔离其原提示消费者。
                ctx.push_transform(dx, dy);
                let parent = ctx.get_transform_matrix();
                wb(&mut runtime).draw_sidebar_tooltip(&mut ctx);
                assert_eq!(ctx.get_transform_matrix(), parent, "不能重建或漏弹原变换栈");
                ctx.pop_transform();
                let mut color = theme.colors.bg_popover;
                color[3] = 1.0;
                let bodies = ctx
                    .shape_renderer
                    .debug_fill_rects()
                    .iter()
                    .filter(|shape| {
                        shape.color == color
                            && shape.rect.width >= 44.0
                            && (shape.rect.height - 30.0).abs() < 0.01
                    })
                    .map(|shape| shape.rect)
                    .collect::<Vec<_>>();
                assert_eq!(bodies.len(), 1, "必须绘制原唯一Tooltip表面");
                let popup = bodies[0];
                eprintln!(
                    "SIDEBAR_TOOLTIP_RECT tabs={function_tabs} scale={scale} offset=({dx},{dy}) target={target:?} popup={popup:?}"
                );
                assert!(
                    (popup.x - target.right() - 8.0).abs() < 0.01,
                    "Right按原真实控件Rect加共享8px间距；不得额外112px默认触发面"
                );
                assert!(
                    (popup.y + popup.height * 0.5 - target.y - target.height * 0.5).abs() < 0.01,
                    "不得再加默认32px触发面的一半"
                );
                assert_eq!(author(&mut runtime), before);
                assert_eq!(runtime.focused(), focused);
                assert!(ctx.current_clip().is_none());
                assert_eq!(ctx.get_transform_matrix(), [1., 0., 0., 0., 1., 0.]);
            }
        }
    }
}

#[test]
fn sidebar_tooltip_real_function_tab_uses_original_rect_anchor() {
    exercise(true);
}

#[test]
fn sidebar_tooltip_real_fallback_tool_uses_original_rect_anchor() {
    exercise(false);
}
