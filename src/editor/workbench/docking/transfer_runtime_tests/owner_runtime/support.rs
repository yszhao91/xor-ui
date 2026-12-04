//! 所有坐标来自原Runtime实际布局；通过原树取Tab实例，不做位置缓存。
use super::super::*;
pub(super) const KEY: &str = "chat:one";
pub(super) fn hovered(runtime: &mut UiRuntime) -> Option<String> {
    wb(runtime).read_state(|s| {
        s.chat_editors[KEY]
            .transcript
            .workbench
            .hovered_action
            .as_deref()
            .map(str::to_owned)
    })
}
pub(super) fn hover_settings(runtime: &mut UiRuntime) {
    assert!(wb(runtime).show_panel_raw(KEY));
    render(runtime);
    let (_, bounds) = wb(runtime)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == KEY)
        .expect("真实可见原Chat");
    let bounds = panels::ai::geometry::settings_rect(EditorWorkbench::dock_content_rect(bounds));
    assert!(bounds.width > 0. && bounds.height > 0.);
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        bounds.x + bounds.width / 2.,
        bounds.y + bounds.height / 2.,
    )));
    assert_eq!(hovered(runtime).as_deref(), Some("settings"));
    let owner = wb(runtime).component_id;
    let tab = wb(runtime).panel_tab_instance(KEY).unwrap();
    wb(runtime).read_state(|s| {
        let hover = s.chat_editors[KEY]
            .transcript
            .workbench
            .hovered_action
            .as_ref()
            .unwrap();
        assert_eq!(hover.source.owner, owner);
        assert_eq!(hover.source.tab, tab);
        assert_eq!(hover.panel, KEY);
    });
}
pub(super) fn body_point(runtime: &mut UiRuntime) -> Point {
    assert!(wb(runtime).show_panel_raw(KEY));
    render(runtime);
    let bounds = wb(runtime).read_state(|s| {
        s.chat_editors[KEY]
            .transcript
            .markdown_hits
            .first()
            .expect("原正文实际绘制命中")
            .viewport
    });
    Point::new(bounds.x + 2., bounds.y + 2.)
}
pub(super) fn dragging(runtime: &mut UiRuntime) -> bool {
    wb(runtime).read_state(|s| {
        s.chat_editors[KEY]
            .transcript
            .selection
            .as_ref()
            .is_some_and(|selection| selection.dragging)
    })
}
pub(super) fn input_snapshot(
    runtime: &mut UiRuntime,
) -> (crate::ComponentId, String, Option<String>, Option<usize>) {
    wb(runtime).read_state(|s| {
        let input = &s.chat_editors[KEY].input;
        (
            input.id(),
            input.value().into(),
            input.ime_state.preedit.clone(),
            input.ime_state.cursor,
        )
    })
}
