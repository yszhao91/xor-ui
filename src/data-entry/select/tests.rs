//! 原Select行为合同，保持测试主体。
use super::*;
use crate::core::Theme;

trait SelectTestEvent {
    fn handle_select_event(&mut self, event: &UiEvent) -> bool;
}

impl SelectTestEvent for Select {
    fn handle_select_event(&mut self, event: &UiEvent) -> bool {
        Component::handle_event(self, &mut EventCtx::default(), event) == EventPropagation::Stop
    }
}

fn options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("jack", "Jack"),
        SelectOption::new("lucy", "Lucy"),
        SelectOption::new("tom", "Tom").disabled(true),
        SelectOption::new("china", "China"),
    ]
}

#[test]
fn select_clicks_from_world_coordinates() {
    let mut select = Select::new(SelectConfig::new().options(options())).position(40.0, 20.0);
    select.update_transform(&Transform2D::identity());

    assert!(select.handle_select_event(&UiEvent::pointer_click(Point::new(52.0, 32.0))));
    assert!(select.is_open);

    assert!(select.handle_select_event(&UiEvent::pointer_click(Point::new(52.0, 60.0))));
    assert_eq!(select.selected_value(), Some("jack"));
    assert!(!select.is_open);
}

#[test]
fn select_multiple_toggles_options_and_keeps_dropdown_open() {
    let mut select = Select::new(
        SelectConfig::new()
            .mode(SelectMode::Multiple)
            .options(options()),
    );
    select.is_open = true;

    assert!(select.handle_select_event(&UiEvent::pointer_click(Point::new(8.0, 44.0))));
    assert!(select.is_open);
    assert_eq!(select.get_selected_values(), vec!["jack".to_string()]);

    assert!(select.handle_select_event(&UiEvent::pointer_click(Point::new(8.0, 44.0))));
    assert!(select.get_selected_values().is_empty());
}

#[test]
fn select_ignores_disabled_options() {
    let mut select = Select::new(SelectConfig::new().options(options()));
    select.is_open = true;

    assert!(!select.handle_select_event(&UiEvent::pointer_click(Point::new(8.0, 108.0))));
    assert!(select.get_selected_values().is_empty());
}

#[test]
fn select_allow_clear_clears_selection_without_opening() {
    let mut select =
        Select::new(SelectConfig::new().allow_clear(true).options(options())).value("lucy");
    select.state = SelectState::Hover;

    let clear = select.clear_rect();
    assert!(
        select.handle_select_event(&UiEvent::pointer_click(Point::new(
            clear.x + 2.0,
            clear.y + 2.0,
        )))
    );
    assert!(select.get_selected_values().is_empty());
    assert!(!select.is_open);
}

#[test]
fn select_outside_click_closes_without_consuming() {
    let mut runtime =
        crate::core::UiRuntime::new(Select::new(SelectConfig::new().options(options())));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(10.0, 10.0)));
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(360.0, 240.0)));
    assert!(runtime.overlays().is_empty());
    assert!(
        !runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Select>()
            .unwrap()
            .is_open
    );
}

#[test]
fn select_tab_closes_without_consuming_focus_change() {
    let mut runtime =
        crate::core::UiRuntime::new(Select::new(SelectConfig::new().options(options())));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(10.0, 10.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn select_search_filters_and_enter_selects_visible_option() {
    let select = Select::new(SelectConfig::new().show_search(true).options(options()));
    let mut runtime = crate::core::UiRuntime::new(select);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(10.0, 10.0)));
    runtime.dispatch_event(&UiEvent::Text(crate::core::TextEvent::new("c")));
    runtime.dispatch_event(&UiEvent::Ime(crate::core::ImeEvent::Commit(
        "h".to_string(),
    )));

    let select = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Select>()
        .unwrap();
    assert_eq!(select.search_text, "ch");
    assert_eq!(select.hovered_index, Some(3));

    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    let select = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Select>()
        .unwrap();
    assert_eq!(select.selected_value(), Some("china"));
}

#[test]
fn select_open_bounds_do_not_expand_layout_height() {
    let select = Select::new(SelectConfig::new().options(options())).open(true);
    assert_eq!(select.local_bounds().height, select.control_height());
}

#[test]
fn select_renders_transform_aware_arrow_and_checkmark_lines() {
    let mut ctx = UIRenderContext::new_headless(240, 160, Theme::light());
    let mut select = Select::new(SelectConfig::new().options(options()))
        .position(30.0, 40.0)
        .open(true)
        .value("jack");
    Component::render(&mut select, &mut ctx);

    assert!(
        ctx.shape_renderer.vertices.len() > 12,
        "arrow/checkmark lines should add shape vertices"
    );
}

#[test]
fn select_public_render_delegates_to_component_path() {
    let mut ctx = UIRenderContext::new_headless(240, 160, Theme::light());
    let mut select = Select::new(SelectConfig::new().options(options()))
        .position(30.0, 40.0)
        .open(true)
        .value("jack");

    select.render(&mut ctx);

    assert!(
        ctx.shape_renderer.vertices.len() > 12,
        "public render should use the same styled component content path"
    );
}
