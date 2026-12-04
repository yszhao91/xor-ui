//! 可交互组头只导出原意图，静态/禁用标题不借此获取动作资格。
use super::*;
use crate::{KeyCode, Transform2D, UiRuntime};
fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture(enabled: bool, appearance: ToolbarAppearance) -> UiRuntime {
    let mut value = Toolbar::with_config(
        vec![
            ToolbarItem::group("first", "第一组", ToolbarGroupStyle::IconsOnly)
                .disabled(!enabled)
                .active(true),
            ToolbarItem::button("line", "线段", 64.0).icon(SemanticIcon::Line),
        ],
        ToolbarConfig {
            appearance,
            keyboard_navigation: true,
            ..Default::default()
        },
    )
    .size(240.0, 200.0);
    value.update_transform(&Transform2D::identity());
    UiRuntime::new(value)
}
fn point(runtime: &mut UiRuntime, key: &str) -> Point {
    let rect = toolbar(runtime).item_rect(key).unwrap();
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
#[test]
fn flow_group_header_is_accessible_but_only_host_changes_expansion() {
    let mut runtime = fixture(true, ToolbarAppearance::GroupFlow);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert_eq!(
        toolbar(&mut runtime).focused_key(),
        Some("toolbar/group/first")
    );
    let value = toolbar(&mut runtime);
    let actions = value.accessible_actions();
    assert_eq!(actions[0].name, "第一组");
    assert_eq!(actions[0].role, ToolbarActionRole::Toggle);
    assert_eq!(actions[0].checked, Some(true));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("toolbar/group/first")
    );
    assert!(
        toolbar(&mut runtime).items[0].active,
        "原Toolbar不另存collapsed"
    );
    for appearance in [ToolbarAppearance::GroupFlow, ToolbarAppearance::Ribbon] {
        let mut runtime = fixture(false, appearance);
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
        assert_eq!(toolbar(&mut runtime).focused_key(), Some("line"));
        let point = point(&mut runtime, "toolbar/group/first");
        runtime.dispatch_event(&UiEvent::pointer_click(point));
        assert!(toolbar(&mut runtime).take_clicked_key().is_none());
    }
}
#[test]
fn removed_flow_group_retains_original_tail_barrier_and_next_fresh_down() {
    let mut runtime = fixture(true, ToolbarAppearance::GroupFlow);
    let point = point(&mut runtime, "toolbar/group/first");
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    toolbar(&mut runtime).set_items(vec![
        ToolbarItem::group("new", "新组", ToolbarGroupStyle::IconsOnly)
            .disabled(false)
            .active(true),
    ]);
    runtime.synchronize();
    for event in [UiEvent::pointer_up(point), UiEvent::pointer_click(point)] {
        runtime.dispatch_event(&event);
        assert!(toolbar(&mut runtime).take_clicked_key().is_none());
    }
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("toolbar/group/new")
    );
    assert!(toolbar(&mut runtime).take_clicked_key().is_none());
}
