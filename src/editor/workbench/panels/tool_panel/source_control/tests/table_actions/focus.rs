//! 真实Tab/Arrow焦点与原绘制片段观测；不伪造Focus或Toolbar字段。
use super::*;
use crate::{Component, KeyCode, Toolbar};

fn stage_row(runtime: &mut UiRuntime, row_id: &str) -> (Rect, Point) {
    let root = wb(runtime);
    let (_, bounds) = root
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "scm-fixture")
        .unwrap();
    let rect = root.read_state(|state| {
        let session = &state.tool_panel_sessions["scm-fixture"];
        build(EditorWorkbench::dock_content_rect(bounds), &session.model, session.scroll_y)
            .hits.into_iter().find_map(|(hit, rect)| {
                matches!(hit, ToolPanelHit::TableAction(table, Some(row), _) if table.as_str()=="changes" && row.as_str()==row_id).then_some(rect)
            }).unwrap()
    });
    let (x, y) = root
        .transform
        .world_transform
        .transform_point(rect.x, rect.y);
    let world = Rect::new(x, y, rect.width, rect.height);
    (
        world,
        Point::new(world.x + world.width * 0.5, world.y + world.height * 0.5),
    )
}

fn row_toolbar(runtime: &mut UiRuntime) -> (ComponentId, Option<String>) {
    wb(runtime).with_state(|state| {
        let mut result = None;
        state
            .tool_panel_sessions
            .get_mut("scm-fixture")
            .unwrap()
            .scm_actions
            .visit_controls(&mut |control| {
                let toolbar = control.as_any_mut().downcast_mut::<Toolbar>().unwrap();
                let rows = toolbar.items.iter().any(|item| {
                    let value: (String, Option<String>, String) =
                        serde_json::from_str(&item.key).unwrap();
                    value.0 == "changes" && value.1.is_some()
                });
                if rows {
                    result = Some((toolbar.focus_id(), toolbar.focused_key().map(str::to_owned)));
                }
            });
        result.expect("原可见行Toolbar已投影并注册")
    })
}

#[test]
fn scm_original_runtime_hover_cannot_hide_different_keyboard_action_focus() {
    let mut runtime = ready();
    let input = input_snapshot(&mut runtime);
    let mut next = model();
    next.revision = 8;
    let table = next
        .sections
        .iter_mut()
        .flat_map(|section| &mut section.items)
        .find_map(|item| match item {
            EditorToolPanelItem::Table(table) if table.id.as_str() == "changes" => Some(table),
            _ => None,
        })
        .unwrap();
    let mut row = EditorToolTableRow::new("c/second.rs");
    row.cells.insert("path".into(), "c/second.rs".into());
    table.rows.push(row);
    assert!(wb(&mut runtime).set_tool_panel_model_preserving_drafts(next));
    runtime.synchronize();
    frame(&mut runtime);
    assert_eq!(input_snapshot(&mut runtime), input);

    // 从真实原Input取得焦点，再由原FocusManager Tab到当前行控件。
    let message = wb(&mut runtime).read_state(|state| {
        let input = &state.tool_panel_sessions["scm-fixture"].inputs[&"message".into()];
        input.transform.local_rect_to_world(input.local_bounds())
    });
    let p = Point::new(message.x + 8., message.y + 8.);
    for event in [
        UiEvent::pointer_down(p),
        UiEvent::pointer_up(p),
        UiEvent::pointer_click(p),
    ] {
        runtime.dispatch_event(&event);
    }
    assert_eq!(runtime.focused(), Some(input.0), "原Input实际点击前置");
    let (_, a) = stage_row(&mut runtime, "b/shared.rs");
    let (b, _) = stage_row(&mut runtime, "c/second.rs");
    runtime.dispatch_event(&UiEvent::pointer_move(a));
    let id = row_toolbar(&mut runtime).0;
    for _ in 0..256 {
        if runtime.focused() == Some(id) {
            break;
        }
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    }
    assert_eq!(runtime.focused(), Some(id), "真实Tab必须到原行Toolbar");
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
    let (_, key) = row_toolbar(&mut runtime);
    let target: (String, Option<String>, String) =
        serde_json::from_str(key.as_deref().unwrap()).unwrap();
    assert_eq!(
        target,
        ("changes".into(), Some("c/second.rs".into()), "stage".into())
    );
    assert_eq!(runtime.focused(), Some(id));
    assert!(
        wb(&mut runtime)
            .take_tool_panel_requests_for(&["scm-fixture"])
            .is_empty()
    );
    assert_eq!(input_snapshot(&mut runtime), input);

    let mut ctx = UIRenderContext::new_headless(1440, 900, Theme::light());
    runtime.render(&mut ctx);
    let focus = ctx.theme.colors.primary;
    // 原stroke_rounded_rect的真实直边片段，限定B按钮，不读取私有顶点字段。
    let drawn = ctx.shape_renderer.debug_fill_rects().iter().any(|fill| {
        fill.color == focus
            && fill.rect.height <= 1.01
            && fill.rect.width > 8.
            && fill.rect.x >= b.x
            && fill.rect.right() <= b.right()
            && ((fill.rect.y - b.y).abs() < 0.01 || (fill.rect.bottom() - b.bottom()).abs() < 0.01)
    });
    eprintln!("SCM_KEYBOARD_FOCUS_RENDER actual_focus={id} target={target:?} drawn={drawn}");
    assert!(drawn, "鼠标停A时，真实键盘焦点B仍必须绘制可见原焦点环");

    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    let requests = wb(&mut runtime).take_tool_panel_requests_for(&["scm-fixture"]);
    assert_eq!(requests.len(), 1);
    let EditorToolPanelRequest::Action(action) = &requests[0] else {
        panic!("只允许原动作")
    };
    assert_eq!(action.action_id.as_str(), "stage");
    assert_eq!(action.revision, 8);
    assert_eq!(
        action.table_selections[&"changes".into()],
        vec![EditorToolRowId::from("c/second.rs")]
    );
    assert_eq!(input_snapshot(&mut runtime), input);
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}
