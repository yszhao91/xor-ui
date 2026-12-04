//! 退出/借用WB切换前，同原作者事务无需等下一活跃帧才可取出。
use super::*;
use fixture::*;

fn author(runtime: &mut crate::UiRuntime) -> usize {
    wb(runtime).read_state(|state| state.selected_inspector().session() as *const _ as usize)
}

#[test]
fn runtime_suspension_finish_static_commits_same_author_once_before_host_sync() {
    let mut runtime = fixture();
    let original_input = inspector_draft(&mut runtime);
    let original_author = author(&mut runtime);
    crate::UiRuntime::suspend_component(runtime.root_mut());
    assert_eq!(author(&mut runtime), original_author);
    assert_eq!(
        wb(&mut runtime)
            .state_snapshot()
            .selected_property("position"),
        Some(&crate::InspectorValue::Vector(vec![23.5, 1.5, -4.]))
    );
    assert!(wb(&mut runtime).take_inspector_update().is_some());
    assert!(wb(&mut runtime).take_inspector_update().is_none());
    assert!(wb(&mut runtime).read_state(|state| state.selected_inspector().session().can_undo()));
    // static收尾只完成原控件事务，不伪造或清原FocusManager；宿主后续同步新注册集合。
    assert_eq!(runtime.focused(), Some(original_input));
    crate::UiRuntime::suspend_component(runtime.root_mut());
    assert_eq!(author(&mut runtime), original_author);
    assert!(
        wb(&mut runtime).take_inspector_update().is_none(),
        "重复停用没有第二事务"
    );
    assert_eq!(runtime.focused(), Some(original_input));
    runtime.synchronize();
    assert_eq!(runtime.focused(), None);
    assert!(wb(&mut runtime).take_inspector_update().is_none());
}

#[test]
fn runtime_suspension_finish_does_not_activate_pending_inspector_or_reopen_overlay() {
    let mut runtime = fixture();
    wb(&mut runtime).command_palette.open();
    runtime.synchronize();
    assert!(wb(&mut runtime).command_palette.is_open());
    assert!(
        !runtime.overlays().is_empty(),
        "原Palette overlay已实际协调到Runtime"
    );
    let focus = runtime.focused();
    assert!(wb(&mut runtime).request_inspector_property_edit("position"));
    let original_author = author(&mut runtime);
    for _ in 0..2 {
        crate::UiRuntime::suspend_component(runtime.root_mut());
        assert_eq!(author(&mut runtime), original_author);
        assert_eq!(runtime.focused(), focus, "停用不改原FocusManager");
        assert!(
            !wb(&mut runtime).command_palette.is_open(),
            "已取消的原Palette不得复活"
        );
        wb(&mut runtime).read_state(|state| {
            assert_eq!(state.inspector_edit_request.as_deref(), Some("position"));
            assert!(
                !state
                    .selected_inspector()
                    .property_grid()
                    .is_editing_text_field(),
                "停用不能执行待激活原Inspector请求"
            );
            assert!(!state.selected_inspector().session().can_undo());
        });
        assert!(wb(&mut runtime).take_inspector_update().is_none());
    }
}
