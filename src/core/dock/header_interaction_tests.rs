//! 原 UiRuntime 与 Dock 标题按钮完整序列；Down不能提前创建/隐藏，取消不重放。
use super::*;
use crate::core::{EventCtx, KeyCode, UiRuntime, WindowEvent};

const NEW: Point = Point { x: 552., y: 16. };

fn dock() -> DockLayout {
    let mut dock = DockLayout::new(Rect::new(0., 0., 640., 400.))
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
    dock.set_header_actions(|_| {
        vec![DockHeaderAction {
            command: "session/new",
            icon: "codicon:add",
            tooltip: "新建终端",
            source_token: None,
        }]
    });
    dock.layout();
    dock
}
fn root(runtime: &mut UiRuntime) -> &mut DockLayout {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn release(runtime: &mut UiRuntime, point: Point) {
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
}
fn key_escape() -> UiEvent {
    UiEvent::Keyboard(crate::core::KeyboardEvent::new(
        KeyCode::Escape,
        crate::core::KeyboardEventType::Down,
    ))
}

#[test]
fn dock_header_action_waits_for_release_and_consumes_synthetic_click_once() {
    let mut runtime = UiRuntime::new(dock());
    let id = root(&mut runtime).pointer_capture_registration();
    runtime.dispatch_event(&UiEvent::pointer_down(NEW));
    assert!(
        root(&mut runtime).take_header_commands().is_empty(),
        "Down不得执行动作"
    );
    assert_eq!(runtime.pointer_capture(), id);
    runtime.dispatch_event(&UiEvent::pointer_up(NEW));
    assert_eq!(
        root(&mut runtime).take_header_commands(),
        [DockHeaderCommand {
            command: "session/new",
            source_token: None,
        }]
    );
    assert_eq!(runtime.pointer_capture(), None);
    runtime.dispatch_event(&UiEvent::pointer_click(NEW));
    runtime.dispatch_event(&UiEvent::pointer_up(NEW));
    assert!(root(&mut runtime).take_header_commands().is_empty());
    assert!(!root(&mut runtime).is_dragging_panel());
}

#[test]
fn dock_header_drag_out_escape_leave_blur_and_capture_cancel_never_execute() {
    for cancel in 0..6 {
        let mut runtime = UiRuntime::new(dock());
        runtime.dispatch_event(&UiEvent::pointer_down(NEW));
        assert!(root(&mut runtime).take_header_commands().is_empty());
        match cancel {
            0 => {
                runtime.dispatch_event(&UiEvent::pointer_move(Point::new(10., 100.)));
            }
            1 => {
                runtime.dispatch_event(&key_escape());
            }
            2 => {
                runtime.dispatch_event(&UiEvent::pointer_leave());
            }
            3 => {
                runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
            }
            4 => {
                root(&mut runtime).cancel_pointer_interaction(&mut EventCtx::default());
            }
            _ => {
                let mut right = UiEvent::pointer_up(NEW);
                if let UiEvent::Pointer(pointer) = &mut right {
                    pointer.button = crate::core::PointerButton::Right;
                }
                runtime.dispatch_event(&right);
            }
        }
        release(&mut runtime, NEW);
        assert!(
            root(&mut runtime).take_header_commands().is_empty(),
            "cancel={cancel}"
        );
        assert!(!root(&mut runtime).is_dragging_panel());
        assert!(root(&mut runtime).take_detach_requests().is_empty());
    }
}

#[test]
fn dock_header_changed_tab_command_geometry_or_visibility_rejects_original_press() {
    for change in 0..4 {
        let mut runtime = UiRuntime::new(dock());
        runtime.dispatch_event(&UiEvent::pointer_down(NEW));
        assert!(root(&mut runtime).take_header_commands().is_empty());
        let dock = root(&mut runtime);
        match change {
            0 => {
                dock.activate_tab_by_key("terminal");
            }
            1 => dock.set_header_actions(|_| {
                vec![DockHeaderAction {
                    command: "session/stop",
                    icon: "codicon:trash",
                    tooltip: "终止终端",
                    source_token: None,
                }]
            }),
            2 => {
                dock.set_bounds(Rect::new(0., 0., 650., 400.));
                dock.layout();
            }
            _ => {
                dock.set_panel_visible("panel", false);
                dock.set_panel_visible("panel", true);
            }
        }
        release(&mut runtime, NEW);
        assert!(
            root(&mut runtime).take_header_commands().is_empty(),
            "change={change}"
        );
    }
}

#[test]
fn dock_header_hide_and_maximize_require_matching_release_and_keep_tabs() {
    let mut runtime = UiRuntime::new(dock());
    let maximize = Point::new(590., 16.);
    runtime.dispatch_event(&UiEvent::pointer_down(maximize));
    assert_eq!(root(&mut runtime).maximized_panel(), None);
    release(&mut runtime, maximize);
    assert_eq!(root(&mut runtime).maximized_panel(), Some("panel"));
    runtime.dispatch_event(&UiEvent::pointer_down(maximize));
    release(&mut runtime, Point::new(10., 100.));
    assert_eq!(root(&mut runtime).maximized_panel(), Some("panel"));
    runtime.dispatch_event(&UiEvent::pointer_down(maximize));
    release(&mut runtime, maximize);
    assert_eq!(root(&mut runtime).maximized_panel(), None);
    let hide = Point::new(620., 16.);
    runtime.dispatch_event(&UiEvent::pointer_down(hide));
    assert!(root(&mut runtime).is_panel_visible("panel"));
    release(&mut runtime, hide);
    assert!(!root(&mut runtime).is_panel_visible("panel"));
    assert_eq!(root(&mut runtime).all_tabs().len(), 2);
}

#[test]
fn dock_header_original_capture_cannot_resume_after_another_registered_owner_takes_it() {
    struct Host {
        dock: DockLayout,
        other: crate::Input,
    }
    impl Component for Host {
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn transform(&self) -> &ComponentTransform {
            self.dock.transform()
        }
        fn transform_mut(&mut self) -> &mut ComponentTransform {
            self.dock.transform_mut()
        }
        fn local_bounds(&self) -> Rect {
            self.dock.local_bounds()
        }
        fn render_content(&mut self, _: &mut UIRenderContext) {}
        fn layout_props(&self) -> &LayoutProps {
            self.dock.layout_props()
        }
        fn layout_props_mut(&mut self) -> &mut LayoutProps {
            self.dock.layout_props_mut()
        }
        fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
            visitor(&mut self.dock);
            visitor(&mut self.other);
        }
        fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
            if event.is_key_down(KeyCode::F6) {
                ctx.capture_pointer(self.other.id());
                EventPropagation::Stop
            } else if event.is_key_down(KeyCode::F7) {
                ctx.release_pointer(self.other.id());
                EventPropagation::Stop
            } else {
                self.dock.handle_event(ctx, event)
            }
        }
    }
    let mut runtime = UiRuntime::new(Host {
        dock: dock(),
        other: crate::Input::new(crate::InputConfig::new()),
    });
    runtime.dispatch_event(&UiEvent::pointer_down(NEW));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::F6));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::F7));
    assert_eq!(runtime.pointer_capture(), None);
    release(&mut runtime, NEW);
    let host = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Host>()
        .unwrap();
    assert!(host.dock.take_header_commands().is_empty());
}

#[test]
fn dock_header_clipped_button_cannot_intercept_a_neighboring_panel() {
    let mut dock = dock();
    dock.set_bounds(Rect::new(200., 0., 60., 400.));
    dock.layout();
    let mut runtime = UiRuntime::new(dock);
    let outside = Point::new(175., 16.);
    runtime.dispatch_event(&UiEvent::pointer_down(outside));
    release(&mut runtime, outside);
    assert!(root(&mut runtime).take_header_commands().is_empty());
    assert_eq!(runtime.pointer_capture(), None);
}

#[test]
fn dock_header_layout_cancel_releases_original_capture_without_synthetic_click() {
    let mut runtime = UiRuntime::new(dock());
    runtime.dispatch_event(&UiEvent::pointer_down(NEW));
    assert!(runtime.pointer_capture().is_some());
    root(&mut runtime).set_panel_visible("panel", false);
    root(&mut runtime).set_panel_visible("panel", true);
    runtime.dispatch_event(&UiEvent::pointer_up(NEW));
    assert_eq!(runtime.pointer_capture(), None);
    assert!(root(&mut runtime).take_header_commands().is_empty());
}

#[test]
fn dock_header_capture_cleanup_preserves_real_pending_tab_drag_and_dragging() {
    let mut runtime = UiRuntime::new(dock());
    let id = root(&mut runtime).pointer_capture_registration();
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(20., 16.)));
    runtime.synchronize();
    assert_eq!(runtime.pointer_capture(), id);
    assert!(!root(&mut runtime).is_dragging_panel());
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(50., 16.)));
    assert!(root(&mut runtime).is_dragging_panel());
    runtime.synchronize();
    assert_eq!(runtime.pointer_capture(), id);
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(50., 16.)));
    assert_eq!(runtime.pointer_capture(), None);
    assert!(!root(&mut runtime).is_dragging_panel());
}
