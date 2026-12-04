use crate::core::{Component, EventCtx, KeyCode, Point, Transform2D, UiEvent};

use super::action::{ActionVisualState, action_caption, action_visual_state};
use super::{
    PropertyEditorKind, PropertyGrid, PropertyGridAction, PropertyGridItem, PropertyGridSection,
    PropertyGridValue,
};

fn action_grid(item: PropertyGridItem) -> PropertyGrid {
    let mut grid = PropertyGrid::new(vec![PropertyGridSection::new(
        "actions",
        "Actions",
        vec![item],
    )]);
    grid.update_transform(&Transform2D::identity());
    grid
}

fn action_item() -> PropertyGridItem {
    PropertyGridItem::new("run", "Run", PropertyGridValue::Bool(false))
        .editor(PropertyEditorKind::Action)
}

#[test]
fn action_click_emits_repeatable_pulse_without_retaining_state() {
    let mut grid = action_grid(action_item());
    let mut ctx = EventCtx::default();
    let click = UiEvent::pointer_click(Point::new(180.0, 53.0));

    for _ in 0..2 {
        Component::handle_event(&mut grid, &mut ctx, &click);
        assert_eq!(grid.value("run"), Some(&PropertyGridValue::Bool(false)));
        assert_eq!(
            grid.take_action(),
            Some(PropertyGridAction::ValueChanged {
                section_key: "actions".to_string(),
                property_key: "run".to_string(),
                value: PropertyGridValue::Bool(true),
            })
        );
    }
}

#[test]
fn focused_action_accepts_enter_and_space() {
    let mut grid = action_grid(action_item());
    let mut ctx = EventCtx::default();
    Component::handle_event(
        &mut grid,
        &mut ctx,
        &UiEvent::pointer_click(Point::new(180.0, 53.0)),
    );
    grid.take_action();

    for key in [KeyCode::Enter, KeyCode::Space] {
        Component::handle_event(&mut grid, &mut ctx, &UiEvent::key_down(key));
        assert!(matches!(
            grid.take_action(),
            Some(PropertyGridAction::ValueChanged {
                value: PropertyGridValue::Bool(true),
                ..
            })
        ));
    }
}

#[test]
fn disabled_and_read_only_actions_do_not_emit() {
    for item in [action_item().disabled(true), action_item().read_only(true)] {
        let mut grid = action_grid(item);
        Component::handle_event(
            &mut grid,
            &mut EventCtx::default(),
            &UiEvent::pointer_click(Point::new(180.0, 53.0)),
        );
        assert_eq!(grid.take_action(), None);
    }
}

#[test]
fn action_visual_states_and_caption_are_explicit() {
    let item = action_item();
    assert_eq!(action_caption(&item), "Run");
    assert_eq!(
        action_visual_state(&item, true, true, false, false),
        ActionVisualState::Hovered
    );
    assert_eq!(
        action_visual_state(&item, true, true, true, true),
        ActionVisualState::Pressed
    );
    assert_eq!(
        action_visual_state(&item.clone().disabled(true), true, true, true, true),
        ActionVisualState::Disabled
    );
    assert_eq!(
        action_visual_state(&item.read_only(true), true, true, true, true),
        ActionVisualState::ReadOnly
    );
}

#[test]
fn action_editor_extends_serde_without_breaking_existing_names() {
    assert_eq!(
        serde_json::from_str::<PropertyEditorKind>("\"checkbox\"").unwrap(),
        PropertyEditorKind::Checkbox
    );
    assert_eq!(
        serde_json::to_string(&PropertyEditorKind::Action).unwrap(),
        "\"action\""
    );
    assert_eq!(
        serde_json::from_str::<PropertyEditorKind>("\"action\"").unwrap(),
        PropertyEditorKind::Action
    );
}
