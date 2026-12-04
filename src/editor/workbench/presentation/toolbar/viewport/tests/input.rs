//! Down/Up/Click、禁用项与重排尾事件走原Runtime，不直接调用动作执行器。
use super::*;

fn click(rt: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_move(point),
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        rt.dispatch_event(&event);
    }
}

#[test]
fn visible_tool_clicks_once_disabled_does_nothing_and_tools_keeps_the_full_catalog() {
    for theme in [Theme::light(), Theme::dark()] {
        for scale in [1.0, 1.5, 2.0] {
            let w = fixture();
            let mut rt = UiRuntime::new(w);
            rt.render(&mut UIRenderContext::new_headless_with_scale_factor(
                1600,
                900,
                scale,
                theme.clone(),
            ));
            assert_geometry(root(&mut rt));
            let point = center(root(&mut rt), LINE);
            click(&mut rt, point);
            let commands = root(&mut rt).take_host_commands();
            assert_eq!(commands.len(), 1);
            assert_eq!(commands[0].key, "direct/line");
            let point = center(root(&mut rt), OFFSET);
            click(&mut rt, point);
            assert!(root(&mut rt).take_host_commands().is_empty());
            assert!(
                !root(&mut rt)
                    .dock_layout
                    .get_active_panel_rects()
                    .iter()
                    .any(|(key, _)| key == "tools")
            );
            let before = root(&mut rt).read_state(|s| s.command_shelf.items().to_vec());
            let point = center(root(&mut rt), "window/show/tools");
            click(&mut rt, point);
            assert!(
                root(&mut rt)
                    .dock_layout
                    .get_active_panel_rects()
                    .iter()
                    .any(|(key, _)| key == "tools")
            );
            assert_eq!(
                root(&mut rt).read_state(|s| s.command_shelf.items().to_vec()),
                before
            );
            assert!(root(&mut rt).take_host_commands().is_empty());
        }
    }
}

#[test]
fn moved_or_hidden_toolbar_cancels_old_release_without_dispatching_neighbor_or_canvas_command() {
    let mut rt = UiRuntime::new(fixture());
    rt.render(&mut UIRenderContext::new_headless(
        1600,
        900,
        Theme::light(),
    ));
    let point = center(root(&mut rt), LINE);
    rt.dispatch_event(&UiEvent::pointer_down(point));
    root(&mut rt).set_size(720.0, 640.0);
    root(&mut rt).layout();
    rt.dispatch_event(&UiEvent::pointer_up(point));
    rt.dispatch_event(&UiEvent::pointer_click(point));
    assert!(root(&mut rt).take_host_commands().is_empty());
    root(&mut rt).set_size(1600.0, 900.0);
    root(&mut rt).layout();
    let point = center(root(&mut rt), LINE);
    click(&mut rt, point);
    assert_eq!(root(&mut rt).take_host_commands().len(), 1);
    rt.dispatch_event(&UiEvent::pointer_down(point));
    assert!(root(&mut rt).exit_scene_edit_mode());
    root(&mut rt).layout();
    rt.dispatch_event(&UiEvent::pointer_up(point));
    rt.dispatch_event(&UiEvent::pointer_click(point));
    assert!(root(&mut rt).take_host_commands().is_empty());
    assert!(root(&mut rt).toolbar.items.is_empty());
}
