//! 走原Runtime清理与恢复，不直接伪造悬停值或控件焦点。
use super::*;

fn cancel_hover(event: UiEvent) {
    let mut runtime = ready();
    let original = input_snapshot(&mut runtime);
    let (_, _, point) = stage_target(&mut runtime);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    frame(&mut runtime);
    assert!(wb(&mut runtime).read_state(|state| {
        state.tool_panel_sessions["scm-fixture"]
            .hover_point
            .is_some()
    }));
    assert!(
        wb(&mut runtime)
            .take_tool_panel_requests_for(&["scm-fixture"])
            .is_empty()
    );
    runtime.dispatch_event(&event);
    frame(&mut runtime);
    assert!(
        wb(&mut runtime).read_state(|state| {
            state.tool_panel_sessions["scm-fixture"]
                .hover_point
                .is_none()
        }),
        "原运行时取消必须撤销SCM原悬停事实"
    );
    assert_eq!(input_snapshot(&mut runtime), original);
    assert!(
        wb(&mut runtime)
            .take_tool_panel_requests_for(&["scm-fixture"])
            .is_empty()
    );
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    frame(&mut runtime);
    assert!(wb(&mut runtime).read_state(|state| {
        state.tool_panel_sessions["scm-fixture"]
            .hover_point
            .is_some()
    }));
    assert_eq!(input_snapshot(&mut runtime), original);
}

#[test]
fn scm_table_actions_original_runtime_leave_clears_hover_and_recovers() {
    cancel_hover(UiEvent::pointer_leave());
}

#[test]
fn scm_table_actions_original_runtime_unfocused_clears_hover_and_recovers() {
    cancel_hover(UiEvent::Window(crate::WindowEvent::Unfocused));
}

#[test]
fn scm_table_actions_status_refresh_keeps_stationary_pointer_hover() {
    let mut runtime = ready();
    let original = input_snapshot(&mut runtime);
    let (_, _, point) = stage_target(&mut runtime);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    let hovered =
        wb(&mut runtime).read_state(|state| state.tool_panel_sessions["scm-fixture"].hover_point);
    assert!(hovered.is_some());
    let mut refreshed = model();
    refreshed.revision = 8;
    assert!(wb(&mut runtime).set_tool_panel_model_preserving_drafts(refreshed));
    runtime.synchronize();
    frame(&mut runtime);
    assert_eq!(
        wb(&mut runtime).read_state(|state| state.tool_panel_sessions["scm-fixture"].hover_point),
        hovered,
        "普通Git事实轮询不应让静止鼠标的行hover周期性消失"
    );
    assert_eq!(input_snapshot(&mut runtime), original);
    assert!(
        wb(&mut runtime)
            .take_tool_panel_requests_for(&["scm-fixture"])
            .is_empty()
    );
}
