//! 原可见子树停用仍沿原子控件Blur提交，不强制引入运行时receipt。
use super::*;
use fixture::*;

#[test]
fn runtime_input_lifecycle_visible_inspector_suspension_keeps_original_grid_commit() {
    let mut runtime = fixture();
    inspector_draft(&mut runtime);
    crate::UiRuntime::suspend_component(runtime.root_mut());
    // 原宿主规定完整收尾：子Grid的Blur先产生action，再由原Inspector reconcile提交。
    runtime.synchronize();
    assert_eq!(runtime.focused(), None, "停用后不能复活新Grid焦点");
    assert_eq!(
        wb(&mut runtime)
            .state_snapshot()
            .selected_property("position"),
        Some(&crate::InspectorValue::Vector(vec![23.5, 1.5, -4.])),
    );
    assert!(wb(&mut runtime).read_state(|state| state.selected_inspector().session().can_undo()));
    assert!(wb(&mut runtime).take_inspector_update().is_some());
    assert!(wb(&mut runtime).take_inspector_update().is_none());
}
