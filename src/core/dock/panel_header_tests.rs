//! 真实指针事件验证功能Tab、组操作与标题拖放，不以样式枚举代替交互。
use super::*;
fn dispatch(dock: &mut DockLayout, event: UiEvent) {
    dock.handle_event(&mut crate::core::EventCtx::default(), &event);
}
fn panel() -> DockLayout {
    let mut dock = DockLayout::new(Rect::new(0.0, 0.0, 640.0, 400.0))
        .with_root(DockNode::Panel {
            id: "panel".into(),
            container: DockContainerMetadata::default(),
            tabs: vec![
                PanelTab::new("output", "输出"),
                PanelTab::new("terminal", "终端"),
            ],
            active_tab: 0,
        })
        .with_tab_presentation_policy(|_| DockTabPresentation::Panel);
    dock.layout();
    dock
}
#[test]
fn panel_header_switches_and_reorders_without_recreating_group() {
    let mut dock = panel();
    assert!(dock.panel_tab_close_rect("panel", 1).is_none());
    dispatch(&mut dock, UiEvent::pointer_down(Point::new(80.0, 16.0)));
    dispatch(&mut dock, UiEvent::pointer_move(Point::new(10.0, 16.0)));
    dispatch(&mut dock, UiEvent::pointer_up(Point::new(10.0, 16.0)));
    assert_eq!(
        dock.panel_tab_keys("panel").unwrap(),
        ["terminal", "output"]
    );
    assert_eq!(dock.get_active_panel_rects()[0].0, "terminal");
    assert!(dock.take_detach_requests().is_empty());
}
#[test]
fn group_maximize_and_hide_keep_original_tabs_and_commands_have_no_drag() {
    let mut dock = panel();
    dock.set_header_actions(|_| {
        vec![DockHeaderAction {
            command: "session/new",
            icon: "codicon:add",
            tooltip: "新建",
            source_token: None,
        }]
    });
    dispatch(&mut dock, UiEvent::pointer_down(Point::new(552.0, 16.0)));
    assert!(dock.take_header_commands().is_empty());
    dispatch(&mut dock, UiEvent::pointer_up(Point::new(552.0, 16.0)));
    assert_eq!(
        dock.take_header_commands(),
        [DockHeaderCommand {
            command: "session/new",
            source_token: None,
        }]
    );
    assert!(dock.pending_tab_drag.is_none());
    dispatch(&mut dock, UiEvent::pointer_down(Point::new(590.0, 16.0)));
    assert_eq!(dock.maximized_panel(), None);
    dispatch(&mut dock, UiEvent::pointer_up(Point::new(590.0, 16.0)));
    assert_eq!(dock.maximized_panel(), Some("panel"));
    dispatch(&mut dock, UiEvent::pointer_down(Point::new(620.0, 16.0)));
    assert!(dock.is_panel_visible("panel"));
    dispatch(&mut dock, UiEvent::pointer_up(Point::new(620.0, 16.0)));
    assert!(!dock.is_panel_visible("panel"));
    assert_eq!(dock.all_tabs().len(), 2);
}
#[test]
fn sidebar_header_drop_merges_before_root_top_edge_can_split() {
    let mut dock = panel();
    let root = dock.root.take().unwrap();
    dock.root = Some(DockNode::new_split(
        "root".into(),
        SplitDirection::Horizontal,
        0.3,
        DockNode::new_panel("sidebar".into(), PanelTab::new("files", "文件")),
        root,
    ));
    dock.layout();
    let rect = dock.panel_rect("panel").unwrap();
    dispatch(
        &mut dock,
        UiEvent::pointer_down(Point::new(rect.x + 80.0, 16.0)),
    );
    dispatch(&mut dock, UiEvent::pointer_move(Point::new(70.0, 16.0)));
    // 原生Started回执会调用此清理；单次合并Move后直接Up仍必须保留本地目标。
    assert!(!dock.clear_external_drag_preview());
    dispatch(&mut dock, UiEvent::pointer_up(Point::new(70.0, 16.0)));
    assert_eq!(dock.panel_for_tab("terminal").as_deref(), Some("sidebar"));
    assert_eq!(
        dock.panel_tab_keys("sidebar").unwrap(),
        ["files", "terminal"]
    );
}
