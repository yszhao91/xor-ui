use super::*;
use crate::KeyCode;

#[test]
fn drag_is_transactional_and_cloned_groups_have_distinct_focus_ids() {
    let mut runtime = mounted(TabPlacement::Top);
    let original = tabs(&mut runtime);
    let copy = original.clone();
    assert_ne!(original.id, copy.id);
    let items = &original.layout.as_ref().unwrap().items;
    let center = |r: Rect| Point::new(r.x + r.width * 0.5, r.y + r.height * 0.5);
    let a = center(items[0].1);
    let c = center(items[2].1);
    for cancel in [true, false] {
        assert!(
            runtime
                .dispatch_event(&UiEvent::pointer_down(a))
                .pointer_capture
                .is_some()
        );
        runtime.dispatch_event(&UiEvent::pointer_move(c));
        assert_eq!(tabs(&mut runtime).tabs[0].key, "a");
        let event = if cancel {
            UiEvent::key_down(KeyCode::Escape)
        } else {
            UiEvent::pointer_up(c)
        };
        assert!(runtime.dispatch_event(&event).pointer_capture.is_none());
        assert_eq!(tabs(&mut runtime).tabs[if cancel { 0 } else { 2 }].key, "a");
        assert_eq!(tabs(&mut runtime).config.active_key, "a");
    }
}

#[test]
fn overflow_keyboard_reveals_last_and_wheel_uses_logical_units() {
    let mut runtime = UiRuntime::new(overflowing_tabs());
    let mut ctx = UIRenderContext::new_headless(240, 46, Theme::dark());
    runtime.render(&mut ctx);
    let wheel = UiEvent::Wheel(crate::WheelEvent {
        delta_x: -9.,
        delta_y: 0.,
        wheel_type: crate::WheelType::Pixel,
        position: Point::new(120., 20.),
        modifiers: Default::default(),
    });
    assert!(runtime.dispatch_event(&wheel).consumed);
    assert_eq!(tabs(&mut runtime).scroll_offset, -9.);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    ctx.clear();
    runtime.render(&mut ctx);
    let layout = tabs(&mut runtime).layout.as_ref().unwrap();
    let last = layout.items.last().unwrap().1;
    assert!(last.x >= layout.viewport.x - 0.01 && last.right() <= layout.viewport.right() + 0.01);
}

#[test]
fn editable_add_notifies_once_without_manufacturing_a_tab() {
    let mut value = overflowing_tabs();
    value.config.tab_type = TabType::EditableCard;
    let mut runtime = UiRuntime::new(value);
    runtime.render(&mut UIRenderContext::new_headless(240, 46, Theme::light()));
    let add = tabs(&mut runtime).layout.as_ref().unwrap().add.unwrap();
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_click(Point::new(
                add.x + 10.,
                add.y + 10.
            )))
            .consumed
    );
    assert_eq!(
        tabs(&mut runtime).take_edit(),
        Some((String::new(), EditAction::Add))
    );
    assert!(tabs(&mut runtime).take_edit().is_none());
    assert_eq!(tabs(&mut runtime).tabs.len(), 8);
}
use crate::core::{Theme, UiRuntime};

fn mounted(placement: TabPlacement) -> UiRuntime {
    let mut tabs = Tabs::new(
        TabsConfig {
            tab_placement: placement,
            active_key: "a".into(),
            ..Default::default()
        },
        vec![
            Tab::new("a", "一"),
            Tab::new("b", "二").disabled(true),
            Tab::new("c", "三"),
        ],
    );
    tabs.size = (420., 230.);
    let mut runtime = UiRuntime::new(tabs);
    runtime.render(&mut UIRenderContext::new_headless(420, 230, Theme::dark()));
    runtime
}

fn tabs(runtime: &mut UiRuntime) -> &mut Tabs {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
fn all_placements_support_focus_wrap_arrows_and_edges_without_disabled_stops() {
    for placement in [
        TabPlacement::Top,
        TabPlacement::Bottom,
        TabPlacement::Start,
        TabPlacement::End,
    ] {
        let mut runtime = mounted(placement);
        let (next, previous) = match placement {
            TabPlacement::Top | TabPlacement::Bottom => (KeyCode::Right, KeyCode::Left),
            _ => (KeyCode::Down, KeyCode::Up),
        };
        assert!(!runtime.dispatch_event(&UiEvent::key_down(next)).consumed);
        assert!(
            runtime
                .dispatch_event(&UiEvent::key_down(KeyCode::Tab))
                .focused
                .is_some()
        );
        for (key, active) in [
            (next, "c"),
            (next, "a"),
            (previous, "c"),
            (KeyCode::Home, "a"),
            (KeyCode::End, "c"),
        ] {
            assert!(runtime.dispatch_event(&UiEvent::key_down(key)).consumed);
            assert_eq!(tabs(&mut runtime).config.active_key, active);
        }
    }
}

#[test]
fn vertical_rows_are_real_pointer_targets_only_inside_the_rail() {
    for (placement, x) in [(TabPlacement::Start, 24.), (TabPlacement::End, 396.)] {
        let mut runtime = mounted(placement);
        let height = tabs(&mut runtime).get_tab_bar_height();
        for (x, y, key) in [(x, 1.5, "a"), (210., 2.5, "a"), (x, 2.5, "c")] {
            let p = Point::new(x, y * height);
            runtime.dispatch_event(&UiEvent::pointer_down(p));
            runtime.dispatch_event(&UiEvent::pointer_click(p));
            assert_eq!(tabs(&mut runtime).config.active_key, key);
        }
    }
}

#[test]
fn removing_active_selects_next_enabled_then_previous_then_empty() {
    let mut runtime = mounted(TabPlacement::Top);
    let tabs = tabs(&mut runtime);
    tabs.add_tab(Tab::new("d", "四"));
    tabs.remove_tab("a");
    assert_eq!(tabs.config.active_key, "c");
    tabs.set_active_key("d");
    tabs.remove_tab("d");
    assert_eq!(tabs.config.active_key, "c");
    tabs.remove_tab("c");
    assert!(tabs.config.active_key.is_empty());
    assert!(tabs.focus_registration().is_none());
}

#[test]
fn replaced_tab_does_not_inherit_a_hit_before_repaint() {
    let mut runtime = mounted(TabPlacement::Top);
    tabs(&mut runtime).tabs[0] = Tab::new("replacement", "替换");
    assert!(
        !runtime
            .dispatch_event(&UiEvent::pointer_click(Point::new(19., 16.)))
            .consumed
    );
}

fn overflowing_tabs() -> Tabs {
    let items = (0..8)
        .map(|index| Tab::new(format!("tab-{index}"), format!("Component {index}")))
        .collect();
    let mut tabs = Tabs::new(TabsConfig::default(), items);
    tabs.size = (240.0, 46.0);
    tabs
}

#[test]
fn horizontal_overflow_renders_explicit_navigation_controls() {
    let mut tabs = overflowing_tabs();
    let mut ctx = UIRenderContext::new_headless(240, 46, Theme::light());
    Component::render(&mut tabs, &mut ctx);

    let controls = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|entry| {
            entry.color == Theme::light().colors.bg_container
                && (entry.rect.width - Tabs::OVERFLOW_CONTROL_WIDTH).abs() <= 0.01
                && (entry.rect.height - 46.0).abs() <= 0.01
        })
        .count();

    assert_eq!(controls, 2);
}

#[test]
fn horizontal_overflow_controls_scroll_in_both_directions() {
    let mut tabs = overflowing_tabs();
    let mut ctx = UIRenderContext::new_headless(240, 46, Theme::light());
    Component::render(&mut tabs, &mut ctx);

    let right = UiEvent::pointer_click(Point::new(208.0, 23.0));
    assert!(matches!(
        tabs.handle_event_internal(&right),
        Some(TabEvent::Scroll(TabScrollDirection::Right))
    ));
    assert!(tabs.scroll_offset < 0.0);

    let after_right = tabs.scroll_offset;
    let left = UiEvent::pointer_click(Point::new(32.0, 23.0));
    assert!(matches!(
        tabs.handle_event_internal(&left),
        Some(TabEvent::Scroll(TabScrollDirection::Left))
    ));
    assert!(tabs.scroll_offset > after_right);
}

#[test]
fn hover_requests_redraw_through_the_runtime_contract() {
    let tabs = overflowing_tabs();
    let mut runtime = UiRuntime::new(tabs);
    let mut render_ctx = UIRenderContext::new_headless(240, 46, Theme::light());
    runtime.render(&mut render_ctx);

    let outcome = runtime.dispatch_event(&UiEvent::pointer_move(Point::new(60.0, 23.0)));

    assert!(outcome.redraw_requested);
}

#[test]
fn pending_tab_insertion_does_not_apply_old_hit_regions() {
    let mut tabs = Tabs::new(TabsConfig::default(), vec![Tab::new("first", "First")]);
    tabs.set_bounds(Rect::new(0.0, 0.0, 360.0, 100.0));
    let mut renderer = UIRenderContext::new_headless(360, 100, Theme::light());
    Component::render(&mut tabs, &mut renderer);
    // 外部可以在两次绘制之间更新公开标签列表，输入不得越界或选错对象。
    tabs.tabs.push(Tab::new("second", "Second"));
    let event = UiEvent::pointer_move(Point::new(300.0, 12.0));
    assert!(tabs.handle_event_internal(&event).is_none());
}
