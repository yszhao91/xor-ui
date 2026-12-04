//! 文件提示业务目标与旧交互控制；全部以公开Runtime事件取得原hover。
use super::*;
#[path = "file_tooltip/fixture.rs"]
mod fixture;
use fixture::{page, *};

#[test]
fn explorer_file_tooltip_uses_original_path_catalog_and_row_geometry() {
    for theme in [crate::editor_light_theme(), crate::editor_dark_theme()] {
        for scale in [1., 2.] {
            let mut rt = fixture(PROJECT);
            absent(&mut rt);
            let before = root(&mut rt).selected_entity_ids();
            let focus = rt.focused();
            move_to(&mut rt, FILE);
            assert_eq!(
                root(&mut rt)
                    .read_state(|s| s.project_browser.hovered.clone())
                    .as_deref(),
                Some(FILE)
            );
            visible(&mut rt, &caption(PROJECT, FILE), theme.clone(), scale);
            assert_eq!(root(&mut rt).selected_entity_ids(), before);
            assert_eq!(rt.focused(), focus);
            assert!(root(&mut rt).take_host_commands().is_empty());
        }
    }
}

#[test]
fn explorer_file_tooltip_revokes_leave_unfocus_down_and_original_layout() {
    let mut rt = fixture(PROJECT);
    for event in [
        UiEvent::pointer_leave(),
        UiEvent::Window(crate::WindowEvent::Unfocused),
    ] {
        move_to(&mut rt, FILE);
        visible(
            &mut rt,
            &caption(PROJECT, FILE),
            crate::editor_light_theme(),
            1.,
        );
        rt.dispatch_event(&event);
        absent(&mut rt);
    }
    rt.dispatch_event(&UiEvent::Window(crate::WindowEvent::Focused));
    let world = move_to(&mut rt, FILE);
    rt.dispatch_event(&UiEvent::pointer_down(Point::new(
        world.x + 40.,
        world.y + 11.,
    )));
    absent(&mut rt);
    rt.dispatch_event(&UiEvent::pointer_up(Point::new(
        world.x + 40.,
        world.y + 11.,
    )));
    rt.dispatch_event(&UiEvent::pointer_click(Point::new(
        world.x + 40.,
        world.y + 11.,
    )));
    move_to(&mut rt, FILE);
    visible(
        &mut rt,
        &caption(PROJECT, FILE),
        crate::editor_light_theme(),
        1.,
    );
    root(&mut rt).transform_mut().set_position(24., 16.);
    root(&mut rt).update_transform(&Transform2D::identity());
    // Runtime::render不会先synchronize；绘制本身也必须拒旧父变换资格。
    absent(&mut rt);
    move_to(&mut rt, FILE);
    visible(
        &mut rt,
        &caption(PROJECT, FILE),
        crate::editor_dark_theme(),
        2.,
    );
    let panel = root(&mut rt)
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "explorer")
        .unwrap()
        .1;
    let content = EditorWorkbench::dock_content_rect(panel);
    let world = root(&mut rt).transform.local_rect_to_world(content);
    click(&mut rt, Point::new(world.x + 40., world.y + 11.));
    assert!(root(&mut rt).read_state(|s| s.project_browser.chrome.root_collapsed));
    absent(&mut rt);
    click(&mut rt, Point::new(world.x + 40., world.y + 11.));
    paint(&mut rt, "", crate::editor_light_theme(), 1.);
    move_to(&mut rt, FILE);
    visible(
        &mut rt,
        &caption(PROJECT, FILE),
        crate::editor_light_theme(),
        1.,
    );
    let (_, world) = row(&mut rt, FILE);
    rt.dispatch_event(&UiEvent::Wheel(crate::WheelEvent {
        modifiers: Default::default(),
        delta_x: 0.,
        delta_y: -1.,
        wheel_type: crate::WheelType::Line,
        position: Point::new(world.x + 40., world.y + 11.),
    }));
    assert!(root(&mut rt).read_state(|s| s.project_browser.explorer.current_scroll_row() > 0));
    absent(&mut rt);
    assert!(root(&mut rt).take_host_commands().is_empty());
}

#[test]
fn explorer_file_tooltip_keeps_new_host_source_against_old_host_tail() {
    let mut source = fixture(PROJECT);
    move_to(&mut source, FILE);
    visible(
        &mut source,
        &caption(PROJECT, FILE),
        crate::editor_light_theme(),
        1.,
    );
    assert!(
        root(&mut source)
            .dock_layout
            .detach_tab_by_key("explorer", Point::new(1300., 80.))
    );
    let request = root(&mut source).take_detach_requests().pop().unwrap();
    let target = root(&mut source)
        .detached_from_container(request.tab.clone(), request.container.clone(), 720., 600.)
        .unwrap();
    let mut target = crate::UiRuntime::new(target);
    root(&mut source).commit_detach_request(request).unwrap();
    source.synchronize();
    root(&mut target).activate_detached_host();
    paint(&mut target, "", crate::editor_light_theme(), 1.);
    absent(&mut source);
    move_to(&mut target, FILE);
    visible(
        &mut target,
        &caption(PROJECT, FILE),
        crate::editor_light_theme(),
        1.,
    );
    source.dispatch_event(&UiEvent::pointer_leave());
    source.dispatch_event(&UiEvent::pointer_move(Point::new(4., 4.)));
    absent(&mut source);
    visible(
        &mut target,
        &caption(PROJECT, FILE),
        crate::editor_light_theme(),
        1.,
    );
    assert!(root(&mut source).take_host_commands().is_empty());
    assert!(root(&mut target).take_host_commands().is_empty());
}

#[test]
fn explorer_file_tooltip_cannot_reuse_republished_directory_or_display_root() {
    let mut rt = fixture(PROJECT);
    move_to(&mut rt, FILE);
    visible(
        &mut rt,
        &caption(PROJECT, FILE),
        crate::editor_light_theme(),
        1.,
    );
    root(&mut rt).publish_project_directory(page());
    absent(&mut rt);
    move_to(&mut rt, FILE);
    visible(
        &mut rt,
        &caption(PROJECT, FILE),
        crate::editor_light_theme(),
        1.,
    );
    assert!(root(&mut rt).replace_asset_model(EditorAssetModel::new("未打开项目", vec![])));
    absent(&mut rt);
    move_to(&mut rt, FILE);
    visible(
        &mut rt,
        &caption("未打开项目", FILE),
        crate::editor_light_theme(),
        1.,
    );
    assert!(root(&mut rt).take_host_commands().is_empty());
}

#[test]
fn explorer_file_hover_selection_and_single_original_open_remain_available() {
    let mut rt = fixture(PROJECT);
    let world = move_to(&mut rt, FILE);
    assert_eq!(
        root(&mut rt)
            .read_state(|s| s.project_browser.hovered.clone())
            .as_deref(),
        Some(FILE)
    );
    let p = Point::new(world.x + 40., world.y + 11.);
    click(&mut rt, p);
    assert_eq!(
        root(&mut rt)
            .read_state(|s| s.project_browser.selected.clone())
            .as_deref(),
        Some(FILE)
    );
    assert!(root(&mut rt).take_host_commands().is_empty());
    rt.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    let commands = root(&mut rt).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "project/open_entry");
    let payload: serde_json::Value =
        serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["path"], FILE);
}

#[path = "file_tooltip/non_native.rs"]
mod non_native;

#[path = "file_tooltip/multiline.rs"]
mod multiline;
