//! 工具页面的正文溢出不影响固定标题、操作区或作者值。
use super::*;
use crate::core::{DockDirection, UiRuntime, WindowEvent};
use crate::editor::workbench::host::{
    EditorToolPanelItem, EditorToolPanelModel, EditorToolReadOnlyText, EditorToolSection,
    EditorToolTextStyle,
};

fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
fn generic_tool_panel_scrollbar_is_visible_draggable_and_cancelable() {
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
                text: "真实工具正文".into(),
                style: EditorToolTextStyle::Plain,
            })
        })
        .collect();
    let mut model = EditorToolPanelModel::new("long-tool", "测试工具");
    model.sections.push(section);
    assert!(workbench.set_tool_panel_model(model.clone()));
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    // 注册时Center已激活；activate返回的是是否改变，真实面板由下方Dock几何确认。
    workbench.activate_panel_tab("long-tool");
    let bounds = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find_map(|(id, rect)| {
            (id == "long-tool").then(|| EditorWorkbench::dock_content_rect(rect))
        })
        .unwrap();
    let mut runtime = UiRuntime::new(workbench);
    let mut ctx = UIRenderContext::new_headless(1200, 760, crate::Theme::light());
    runtime.render(&mut ctx);
    let layout = root(&mut runtime)
        .read_state(|s| panels::tool_panel::layout_for_state("long-tool", bounds, s).unwrap());
    let metrics = panels::tool_panel::scrollbar::metrics(&layout, 0.0).unwrap();
    assert!(layout.content_clip.right() < metrics.track.x);
    assert_eq!(layout.header.bottom(), layout.content_clip.y);
    let start = Point::new(metrics.thumb.x + 3.0, metrics.thumb.y + 3.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(start))
            .pointer_capture
            .is_some()
    );
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        start.x,
        metrics.track.bottom() + 100.0,
    )));
    assert_eq!(
        root(&mut runtime).read_state(|s| s.tool_panel_sessions["long-tool"].scroll_y),
        layout.max_scroll
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::Window(WindowEvent::Unfocused))
            .pointer_capture
            .is_none()
    );
    root(&mut runtime).read_state(|s| {
        assert_eq!(s.tool_panel_sessions["long-tool"].model, model);
        assert!(s.tool_panel_sessions["long-tool"].scroll_drag.is_none());
    });
    assert!(root(&mut runtime).take_tool_panel_requests().is_empty());
}
