//! 真实文本浮窗共享原作者；两棵原Dock/两套原Runtime独立，不手造拖动/选文状态。
use super::*;

pub(super) fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
pub(super) fn content(runtime: &mut UiRuntime, key: &str) -> Rect {
    root(runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(id, rect)| (id == key).then(|| EditorWorkbench::dock_content_rect(rect)))
        .expect("该原页面必须实际可见")
}
pub(super) fn render(runtime: &mut UiRuntime, width: u32, height: u32) {
    runtime.render(&mut UIRenderContext::new_headless(
        width,
        height,
        crate::Theme::light(),
    ));
}
pub(super) fn pair(mut workbench: EditorWorkbench) -> (UiRuntime, UiRuntime) {
    workbench.open_text_document("floating.txt", "浮窗原作者".into());
    let tab = workbench
        .take_panel("text:floating.txt")
        .expect("真实原Tab移出");
    let mut floating = workbench.detached_from(tab, 640.0, 480.0);
    workbench.update_transform(&Transform2D::identity());
    floating.update_transform(&Transform2D::identity());
    workbench.layout();
    floating.layout();
    assert!(Arc::ptr_eq(&workbench.state, &floating.state));
    assert_ne!(workbench.component_id, floating.component_id);
    assert!(!floating.dock_layout.contains_tab_key("output_log"));
    assert!(!floating.dock_layout.contains_tab_key("long-tool"));
    assert!(!floating.dock_layout.contains_tab_key("hierarchy"));
    let mut source = UiRuntime::new(workbench);
    let mut target = UiRuntime::new(floating);
    render(&mut target, 640, 480);
    render(&mut source, 1200, 760);
    assert!(content(&mut target, "text:floating.txt").width > 0.0);
    (source, target)
}
pub(super) fn foreign_move(target: &mut UiRuntime) {
    let rect = content(target, "text:floating.txt");
    target.dispatch_event(&UiEvent::pointer_move(Point::new(
        rect.x + 30.0,
        rect.y + 30.0,
    )));
}
pub(super) fn shortcut(runtime: &mut UiRuntime, key: KeyCode) -> crate::core::RuntimeOutcome {
    let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
    event.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(event))
}
