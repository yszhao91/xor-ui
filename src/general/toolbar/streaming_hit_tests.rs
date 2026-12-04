//! 原竖向固定数值oracle和真实Runtime；不创建第二命中或焦点权威。
use super::*;
use crate::{KeyCode, Transform2D, UiRuntime};

fn value(appearance: ToolbarAppearance) -> Toolbar {
    let mut value = Toolbar::with_config(
        vec![
            ToolbarItem::icon_button("a", SemanticIcon::Save, 20.),
            ToolbarItem::icon_button("b", SemanticIcon::Save, 20.)
                .placement(ToolbarItemPlacement::End),
            ToolbarItem::icon_button("c", SemanticIcon::Save, 20.),
            ToolbarItem::icon_button("d", SemanticIcon::Save, 20.)
                .placement(ToolbarItemPlacement::End),
        ],
        ToolbarConfig {
            height: 40.,
            button_height: 10.,
            padding_x: 0.,
            gap: 0.,
            appearance,
            show_surface: false,
            show_tooltips: false,
            keyboard_navigation: true,
            ..ToolbarConfig::default()
        },
    )
    .size(20., 40.);
    value.update_transform(&Transform2D::identity());
    value
}

#[test]
fn toolbar_s3_streaming_keeps_literal_end_start_geometry_and_boundary_precedence() {
    for appearance in [
        ToolbarAppearance::Vertical,
        ToolbarAppearance::NavigationRail,
    ] {
        let mut value = value(appearance);
        let expected = vec![
            (0, Rect::new(0., 0., 20., 10.)),
            (1, Rect::new(0., 20., 20., 10.)),
            (2, Rect::new(0., 10., 20., 10.)),
            (3, Rect::new(0., 30., 20., 10.)),
        ];
        assert_eq!(value.vertical_item_rects(), expected);
        let mut order = Vec::new();
        value.visit_vertical_item_rects(|index, rect| order.push((index, rect)));
        assert_eq!(
            order,
            vec![expected[3], expected[1], expected[0], expected[2]]
        );
        assert_eq!(
            value.item_key_at_local_point(Point::new(5., 20.), false),
            Some("b")
        );
        value.set_disabled("b", true);
        assert_eq!(
            value.item_key_at_local_point(Point::new(5., 20.), false),
            Some("c")
        );
        assert_eq!(
            value.item_key_at_local_point(Point::new(5., 20.), true),
            Some("b")
        );
        value.set_viewport(Some(Rect::new(0., 0., 20., 15.)));
        assert_eq!(
            value.item_key_at_local_point(Point::new(5., 20.), true),
            None
        );
    }
}

#[test]
fn toolbar_s3_streaming_known_grid_matches_original_index_first_contract() {
    for appearance in [
        ToolbarAppearance::Vertical,
        ToolbarAppearance::NavigationRail,
    ] {
        let mut value = value(appearance);
        value.set_disabled("b", true);
        let literal = [
            ("a", 0., false),
            ("b", 20., true),
            ("c", 10., false),
            ("d", 30., false),
        ];
        for include in [false, true] {
            for x in -1..=21 {
                for y in -1..=41 {
                    let point = Point::new(x as f32, y as f32);
                    let expected = literal.iter().find_map(|(key, top, disabled)| {
                        ((include || !disabled) && Rect::new(0., *top, 20., 10.).contains(point))
                            .then_some(*key)
                    });
                    assert_eq!(value.item_key_at_local_point(point, include), expected);
                }
            }
        }
    }
}

fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
fn toolbar_s3_real_runtime_preserves_hover_and_single_release_keyboard_owner() {
    let mut runtime = UiRuntime::new(value(ToolbarAppearance::Vertical));
    runtime.synchronize();
    let point = Point::new(5., 5.);
    for _ in 0..8 {
        let outcome = runtime.dispatch_event(&UiEvent::pointer_move(point));
        assert!(outcome.application_actions.is_empty() && outcome.clipboard_commands.is_empty());
        assert_eq!(toolbar(&mut runtime).hovered_key(), Some("a"));
        assert!(toolbar(&mut runtime).take_clicked_key().is_none());
    }
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("a")
    );
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(toolbar(&mut runtime).take_clicked_key().is_none());
    let focus = toolbar(&mut runtime).focus_id();
    assert_eq!(runtime.focused(), Some(focus));
    toolbar(&mut runtime).set_disabled("b", true);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
    assert_eq!(toolbar(&mut runtime).focused_key(), Some("c"));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        toolbar(&mut runtime).take_clicked_key().as_deref(),
        Some("c")
    );
}
