//! 原Input三个内容写入点、Clone与serde；不另建编辑历史。
use crate::{Component, EventCtx, Input, InputConfig, InputType, TextEvent, UiEvent};
#[test]
fn original_input_content_generation_tracks_value_range_history_and_saved_normalization() {
    let mut input = Input::with_value("original");
    let initial = input.content_generation();
    input.set_value("original");
    assert_eq!(input.content_generation(), initial);
    input.replace_grapheme_range(0, 8, "edited").unwrap();
    let edited = input.content_generation();
    assert_ne!(edited, initial);
    assert!(input.undo_text());
    let undo = input.content_generation();
    assert_ne!(undo, edited);
    assert!(input.redo_text());
    let redo = input.content_generation();
    assert_ne!(redo, undo);
    assert!(input.reconcile_saved_text("edited", "canonical"));
    let normalized = input.content_generation();
    assert_ne!(normalized, redo);
    assert!(!input.reconcile_saved_text("canonical", "canonical"));
    assert_eq!(input.content_generation(), normalized);
    let clone = input.clone();
    assert_eq!(clone.id(), input.id());
    assert_eq!(clone.content_generation(), normalized);
    assert_eq!(clone.value(), input.value());
    let encoded = serde_json::to_value(&input).unwrap();
    assert!(encoded.get("content_generation").is_none());
    let restored: Input = serde_json::from_value(encoded).unwrap();
    assert_eq!(restored.content_generation(), 0);
    assert_eq!(restored.value(), "canonical");
    input.set_value("new-source");
    assert_ne!(input.content_generation(), normalized);
}
#[test]
fn original_password_input_reports_real_value_write_without_history_or_extra_snapshot() {
    let mut config = InputConfig::new().value("secret");
    config.input_type = InputType::Password;
    let mut input = Input::new(config);
    input.focused = true;
    let before = input.content_generation();
    input.handle_event(
        &mut EventCtx::default(),
        &UiEvent::Text(TextEvent::new("密")),
    );
    assert_ne!(input.content_generation(), before);
    assert_eq!(input.value(), "secret密");
    assert!(!input.can_undo_text());
    let before = input.content_generation();
    input.handle_event(&mut EventCtx::default(), &UiEvent::Text(TextEvent::new("")));
    assert_eq!(input.content_generation(), before);
}
