//! 原设置窗口保存及取消合同。
use super::*;
use crate::{Point, Theme, UiRuntime};

#[test]
fn save_and_cancel_emit_typed_host_actions() {
    let model = EditorSettingsModel::new(EditorSettingKind::Project);
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model, 800.0, 600.0));

    let save = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorSettingsWindow>()
        .unwrap()
        .action_rects()
        .1;
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        save.x + 4.0,
        save.y + 4.0,
    )));
    assert_eq!(
        outcome.application_actions[0].name,
        EDITOR_SETTINGS_APPLY_ACTION
    );

    let cancel = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorSettingsWindow>()
        .unwrap()
        .action_rects()
        .0;
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        cancel.x + 4.0,
        cancel.y + 4.0,
    )));
    assert_eq!(
        outcome.application_actions[0].name,
        EDITOR_SETTINGS_CLOSE_ACTION
    );

    let mut ctx = UIRenderContext::new_headless(800, 600, Theme::light());
    runtime.render(&mut ctx);
    assert!(!ctx.shape_renderer.debug_fill_rects().is_empty());
}
