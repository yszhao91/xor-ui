//! 原工具正文取得原根捕获后，外窗Unfocused不能清理其共享滚动会话。
use super::{fixture::*, *};
use crate::editor::workbench::host::{
    EditorToolPanelItem, EditorToolPanelModel, EditorToolReadOnlyText, EditorToolSection,
    EditorToolTextStyle,
};

#[test]
fn before_foreign_text_window_unfocus_keeps_original_tool_scroll_drag() {
    let (mut source, mut target, model) = tool_pair();
    let bounds = content(&mut source, "long-tool");
    let layout = root(&mut source)
        .read_state(|s| panels::tool_panel::layout_for_state("long-tool", bounds, s).unwrap());
    let metrics = panels::tool_panel::scrollbar::metrics(&layout, 0.0).unwrap();
    let start = Point::new(metrics.thumb.x + 3.0, metrics.thumb.y + 3.0);
    let identity = root(&mut source).component_id;
    let down = source.dispatch_event(&UiEvent::pointer_down(start));
    assert_eq!(down.pointer_capture, Some(identity));
    assert!(
        root(&mut source).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_drag.is_some())
    );
    target.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert_eq!(source.pointer_capture(), Some(identity));
    assert!(
        root(&mut source).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_drag.is_some()),
        "外窗无权清除本窗真实持有的工具拖动"
    );
    source.dispatch_event(&UiEvent::pointer_move(Point::new(
        start.x,
        metrics.track.bottom() + 100.0,
    )));
    assert_eq!(
        root(&mut source).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_y),
        layout.max_scroll
    );
    let unfocused = source.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert!(unfocused.pointer_capture.is_none());
    root(&mut source).read_state(|s| {
        assert!(s.tool_panel_sessions["long-tool"].scroll_drag.is_none());
        assert_eq!(s.tool_panel_sessions["long-tool"].model, model);
    });
    assert!(root(&mut source).take_tool_panel_requests().is_empty());
}

pub(super) fn tool_pair() -> (UiRuntime, UiRuntime, EditorToolPanelModel) {
    let mut workbench = EditorWorkbench::new(1200.0, 760.0);
    assert!(workbench.register_tool_panel(
        EditorPanelDescriptor {
            id: "long-tool".into(),
            label: "长工具页面".into(),
            category: "test".into(),
            allow_close: true,
            allow_detach: true,
        },
        "inspector",
        DockDirection::Center
    ));
    let mut section = EditorToolSection::new("content", "正文");
    section.items = (0..40)
        .map(|i| {
            EditorToolPanelItem::ReadOnlyText(EditorToolReadOnlyText {
                label: format!("设置 {i}"),
                text: "原工具正文".into(),
                style: EditorToolTextStyle::Plain,
            })
        })
        .collect();
    let mut model = EditorToolPanelModel::new("long-tool", "测试工具");
    model.sections.push(section);
    assert!(workbench.set_tool_panel_model(model.clone()));
    let (source, target) = pair(workbench);
    (source, target, model)
}
