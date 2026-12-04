//! 一个真实Toolbar混合组、Runtime焦点、原提示和单次执行合同。
use super::*;
use crate::{KeyCode, Theme, Transform2D, UiRuntime};
fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> Toolbar {
    let mut value = Toolbar::with_config(
        vec![
            ToolbarItem::group("transform", "变换", ToolbarGroupStyle::IconsOnly),
            ToolbarItem::toggle("move", "移动", 68.0)
                .icon(SemanticIcon::Move3D)
                .tooltip("移动 · W"),
            ToolbarItem::button("disabled", "不可用旋转", 68.0)
                .icon(SemanticIcon::Rotate3D)
                .disabled(true),
            ToolbarItem::group("draw", "绘制", ToolbarGroupStyle::IconAndText),
            ToolbarItem::button("line", "线段", 68.0).icon(SemanticIcon::Line),
        ],
        ToolbarConfig {
            appearance: ToolbarAppearance::GroupFlow,
            keyboard_navigation: true,
            show_tooltips: true,
            ..Default::default()
        },
    )
    .position(20.0, 30.0)
    .size(320.0, 240.0);
    value.update_transform(&Transform2D::identity());
    value
}
fn command_point(toolbar: &Toolbar, key: &str) -> Point {
    let rect = toolbar.item_rect(key).unwrap();
    Point::new(
        rect.x + 20.0 + rect.width * 0.5,
        rect.y + 30.0 + rect.height * 0.5,
    )
}
#[test]
fn one_toolbar_keeps_per_group_geometry_full_names_and_original_action_once() {
    let toolbar = fixture();
    assert_eq!(toolbar.item_rect("move").unwrap().width, 28.0);
    assert_eq!(toolbar.item_rect("move").unwrap().height, 28.0);
    assert_eq!(toolbar.item_rect("line").unwrap().height, 36.0);
    let names = toolbar.accessible_actions();
    assert_eq!(names[0].name, "移动");
    assert_eq!(names[0].tooltip, "移动 · W");
    assert_eq!(names[0].checked, Some(false));
    assert!(names[1].disabled);
    let point = command_point(&toolbar, "move");
    let mut runtime = UiRuntime::new(toolbar);
    let mut actions = Vec::new();
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
        if let Some(key) = self::toolbar(&mut runtime).take_clicked_key() {
            actions.push(key);
        }
    }
    assert_eq!(actions, ["move"]);
    assert!(self::toolbar(&mut runtime).items[1].active);
    let point = command_point(self::toolbar(&mut runtime), "disabled");
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(self::toolbar(&mut runtime).take_clicked_key().is_none());
}
#[test]
fn keyboard_uses_one_focus_skips_disabled_and_same_key_executor() {
    let mut runtime = UiRuntime::new(fixture());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert_eq!(toolbar(&mut runtime).focused_key(), Some("move"));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Right));
    assert_eq!(toolbar(&mut runtime).focused_key(), Some("line"));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("line")
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    assert_eq!(toolbar(&mut runtime).focused_key(), Some("move"));
}
#[test]
fn disabled_hover_keeps_original_tooltip_but_viewport_and_menu_hover_clear_block_it() {
    let mut toolbar = fixture();
    let point = command_point(&toolbar, "disabled");
    let mut events = crate::EventCtx::default();
    toolbar.handle_event(&mut events, &UiEvent::pointer_move(point));
    assert_eq!(toolbar.hovered_key(), Some("disabled"));
    let mut render = UIRenderContext::new_headless(800, 600, Theme::dark());
    toolbar.render_action_tooltip(&mut render);
    assert!(
        !render.shape_renderer.vertices.is_empty(),
        "实际原Tooltip必须生成绘制指令"
    );
    toolbar.clear_hover_state(&mut events);
    let mut closed = UIRenderContext::new_headless(800, 600, Theme::dark());
    toolbar.render_action_tooltip(&mut closed);
    assert!(closed.shape_renderer.vertices.is_empty());
    toolbar.set_viewport(Some(Rect::new(0.0, 100.0, 320.0, 20.0)));
    toolbar.handle_event(&mut events, &UiEvent::pointer_click(point));
    assert!(toolbar.take_clicked_key().is_none());
}
#[test]
fn unqualified_group_falls_back_whole_and_does_not_borrow_a_generic_icon() {
    let mut toolbar = fixture();
    toolbar.items[2].icon = None;
    assert_eq!(
        toolbar.group_fallbacks(),
        [("transform".into(), ToolbarGroupFallback::MissingIcon)]
    );
    assert_eq!(toolbar.item_rect("move").unwrap().height, 36.0);
    assert!(toolbar.items[2].icon.is_none());
}

#[test]
fn light_dark_and_dpi_keep_compact_icons_at_original_logical_size() {
    for theme in [Theme::light(), Theme::dark()] {
        let value = fixture();
        let before = value.item_rect("move").unwrap();
        let mut runtime = UiRuntime::new(value);
        runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::ScaleFactorChanged {
            scale_factor: 2.0,
        }));
        assert_eq!(toolbar(&mut runtime).item_rect("move"), Some(before));
        let mut context = UIRenderContext::new_headless(800, 600, theme);
        runtime.render(&mut context);
        assert!(
            context
                .image_renderer
                .data
                .vertices
                .as_chunks::<4>()
                .0
                .iter()
                .any(|quad| (quad[1].position[0] - quad[0].position[0] - 16.0).abs() < 0.001),
            "原SVG在浅/深主题保持16逻辑像素，DPI由原Runtime/后端负责"
        );
    }
}
