//! 原Runtime控制状态刷新顺序，只检查原工具动作快照，不伪造Git成功。
use super::*;
use crate::{ComponentId, Theme, Transform2D, UIRenderContext, UiRuntime};

fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn frame(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        Theme::light(),
    ));
}

fn ready() -> UiRuntime {
    let mut workbench = EditorWorkbench::new(1440., 900.);
    assert!(workbench.register_tool_panel(
        EditorPanelDescriptor {
            id: "scm-fixture".into(),
            label: "SCM".into(),
            category: "project".into(),
            allow_close: true,
            allow_detach: false,
        },
        "hierarchy",
        DockDirection::Center,
    ));
    assert!(workbench.set_tool_panel_model(model()));
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let mut runtime = UiRuntime::new(workbench);
    runtime.synchronize();
    frame(&mut runtime);
    assert!(runtime.overlays().is_empty());
    wb(&mut runtime).take_tool_panel_requests_for(&["scm-fixture"]);
    runtime
}

fn stage_target(runtime: &mut UiRuntime) -> (String, Rect, Point) {
    let root = wb(runtime);
    let content = root
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(key, bounds)| {
            (key == "scm-fixture").then(|| EditorWorkbench::dock_content_rect(bounds))
        })
        .expect("原SCM页签真实可见");
    let (path, rect) = root.read_state(|state| {
        let session = &state.tool_panel_sessions["scm-fixture"];
        let layout = build(content, &session.model, session.scroll_y);
        layout
            .hits
            .iter()
            .find_map(|(hit, rect)| match hit {
                ToolPanelHit::TableAction(table, Some(row), action)
                    if table.as_str() == "changes" && action.as_str() == "stage" =>
                {
                    Some((row.to_string(), *rect))
                }
                _ => None,
            })
            .expect("原布局提供实际行内暂存命中")
    });
    let (x, y) = root
        .transform
        .world_transform
        .transform_point(rect.x + rect.width / 2., rect.y + rect.height / 2.);
    (path, rect, Point::new(x, y))
}

fn input_snapshot(runtime: &mut UiRuntime) -> (ComponentId, String) {
    wb(runtime).read_state(|state| {
        let input = &state.tool_panel_sessions["scm-fixture"].inputs[&"message".into()];
        (input.id(), input.value().to_owned())
    })
}

#[test]
fn scm_original_runtime_stage_refresh_cannot_retarget_old_pointer_tail() {
    let mut runtime = ready();
    let input = input_snapshot(&mut runtime);
    let (old_path, old_rect, old_point) = stage_target(&mut runtime);
    assert_eq!(old_path, "b/shared.rs");
    runtime.dispatch_event(&UiEvent::pointer_move(old_point));
    runtime.dispatch_event(&UiEvent::pointer_down(old_point));
    assert!(
        wb(&mut runtime)
            .take_tool_panel_requests_for(&["scm-fixture"])
            .is_empty()
    );

    // 与原Git刷新发布入口一致，只替换事实模型，不直接改pointer/pressed/focus。
    let mut refreshed = model();
    refreshed.revision = 8;
    let table = refreshed
        .sections
        .iter_mut()
        .flat_map(|section| &mut section.items)
        .find_map(|item| match item {
            EditorToolPanelItem::Table(table) if table.id.as_str() == "changes" => Some(table),
            _ => None,
        })
        .unwrap();
    let row = table.rows.first_mut().unwrap();
    row.id = "c/replacement.rs".into();
    row.cells.insert("path".into(), "c/replacement.rs".into());
    assert!(wb(&mut runtime).set_tool_panel_model_preserving_drafts(refreshed));
    runtime.synchronize();
    frame(&mut runtime);
    let (new_path, new_rect, new_point) = stage_target(&mut runtime);
    assert_eq!(new_path, "c/replacement.rs");
    assert_eq!(new_rect, old_rect, "必须真实同坐标替换，不能伪造另一次命中");
    assert_eq!(new_point, old_point);
    assert_eq!(input_snapshot(&mut runtime), input);
    assert!(
        wb(&mut runtime)
            .take_tool_panel_requests_for(&["scm-fixture"])
            .is_empty()
    );

    runtime.dispatch_event(&UiEvent::pointer_up(old_point));
    runtime.dispatch_event(&UiEvent::pointer_click(old_point));
    let stale = wb(&mut runtime).take_tool_panel_requests_for(&["scm-fixture"]);
    eprintln!("SCM_REFRESH_OLD_TAIL old={old_path} new={new_path} requests={stale:?}");
    assert!(stale.is_empty(), "原Down资格不能在新模型尾事件改投另一路径");
    assert_eq!(input_snapshot(&mut runtime), input);

    // 旧尾撤销后，新的真实Down仍可对原新行恰好发出一次合法快照。
    runtime.dispatch_event(&UiEvent::pointer_down(new_point));
    runtime.dispatch_event(&UiEvent::pointer_up(new_point));
    runtime.dispatch_event(&UiEvent::pointer_click(new_point));
    let fresh = wb(&mut runtime).take_tool_panel_requests_for(&["scm-fixture"]);
    assert_eq!(fresh.len(), 1);
    let EditorToolPanelRequest::Action(action) = &fresh[0] else {
        panic!("只能沿原Action请求，不能伪造宿主Git响应");
    };
    assert_eq!(action.action_id.as_str(), "stage");
    assert_eq!(action.revision, 8);
    assert_eq!(action.table_selections.len(), 1);
    assert_eq!(
        action.table_selections[&"changes".into()],
        vec!["c/replacement.rs".into()]
    );
    assert_eq!(input_snapshot(&mut runtime), input);
    assert!(wb(&mut runtime).take_host_commands().is_empty());
}

#[path = "table_actions/hover.rs"]
mod hover_contracts;

#[path = "table_actions/geometry.rs"]
mod geometry_contracts;

#[path = "table_actions/focus.rs"]
mod focus_contracts;

#[path = "table_actions/projection.rs"]
mod projection_contracts;
