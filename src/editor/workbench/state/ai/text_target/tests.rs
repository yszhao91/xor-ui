//! 原正文组件的只读动作、身份失效和真实变换；不冒称原生物理输入。
use super::*;
use crate::core::{ClipboardCommand, ClipboardEvent, EditCommand, Point, UiRuntime};
use crate::editor::workbench::state::ai::{AiMarkdownHit, AiTextSelection};

fn view(parent: Transform2D) -> AiTranscriptViewState {
    let mut view = AiTranscriptViewState::default();
    let render = UIRenderContext::new_headless(800, 600, crate::Theme::light());
    let mut cache = crate::MarkdownCache::default();
    cache.update(&render, "中文🧩 original", 1, 400.0, true);
    view.cache.insert("m:one".into(), cache);
    view.selection = Some(AiTextSelection {
        cache_key: "m:one".into(),
        range: crate::data_display::MarkdownSelection {
            anchor: 0,
            cursor: usize::MAX,
        },
        dragging: false,
    });
    view.markdown_hits.push(AiMarkdownHit {
        message_id: "one".into(),
        cache_key: "m:one".into(),
        origin: Point::new(130.0, 95.0),
        viewport: Rect::new(130.0, 95.0, 400.0, 50.0),
    });
    view.configure_edit_target(Rect::new(120.0, 80.0, 440.0, 150.0), &parent);
    view
}
fn original(runtime: &mut UiRuntime) -> &mut AiTranscriptViewState {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
fn readonly_original_selection_routes_edit_platform_copy_and_keyboard_without_writes() {
    let view = view(Transform2D::identity());
    let id = view.edit_target_id();
    let mut runtime = UiRuntime::new(view);
    runtime.synchronize_native_focus(id, true);
    for event in [
        UiEvent::Edit(EditCommand::Copy),
        UiEvent::Clipboard(ClipboardEvent::Copy),
        {
            let mut key =
                crate::KeyboardEvent::new(crate::KeyCode::C, crate::KeyboardEventType::Down);
            key.ctrl = true;
            UiEvent::Keyboard(key)
        },
    ] {
        assert_eq!(
            runtime.dispatch_event(&event).clipboard_commands,
            vec![ClipboardCommand::Write("中文🧩 original".into())]
        );
    }
    for command in [
        EditCommand::Cut,
        EditCommand::Paste,
        EditCommand::Delete,
        EditCommand::Undo,
        EditCommand::Redo,
    ] {
        let result = runtime.dispatch_event(&UiEvent::Edit(command));
        assert!(result.consumed && result.clipboard_commands.is_empty());
        assert!(result.application_actions.is_empty());
    }
    assert_eq!(
        original(&mut runtime).selected_text().as_deref(),
        Some("中文🧩 original")
    );
    original(&mut runtime).selection = None;
    assert_eq!(
        Component::text_edit_state(original(&mut runtime)),
        Some(TextEditState::default())
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::Edit(EditCommand::Undo))
            .consumed
    );
}

#[test]
fn transcript_identity_is_unique_and_old_conversation_cannot_restore_to_new_author() {
    let first = view(Transform2D::identity());
    let old = first.edit_target_id();
    assert_ne!(old, AiTranscriptViewState::default().edit_target_id());
    assert_ne!(old, first.clone().edit_target_id());
    let mut runtime = UiRuntime::new(first);
    runtime.synchronize_native_focus(old, true);
    original(&mut runtime).renew_edit_target();
    runtime.synchronize_native_focus(old, true);
    assert_eq!(runtime.focused(), None);
    assert!(
        runtime
            .dispatch_event(&UiEvent::Edit(EditCommand::Copy))
            .clipboard_commands
            .is_empty()
    );
}

#[test]
fn focus_and_default_pointer_capture_share_only_the_actual_positive_bounds_identity() {
    let mut view = view(Transform2D::identity());
    let id = view.edit_target_id();
    assert_eq!(view.focus_registration().unwrap().id, id);
    assert_eq!(view.pointer_capture_registration(), Some(id));
    for bounds in [
        Rect::new(120.0, 80.0, 0.0, 150.0),
        Rect::new(120.0, 80.0, 440.0, 0.0),
    ] {
        view.configure_edit_target(bounds, &Transform2D::identity());
        assert_eq!(view.focus_registration(), None);
        assert_eq!(view.pointer_capture_registration(), None);
    }
}

#[test]
fn captured_selection_uses_original_geometry_under_translation_and_scale_and_blur_cancels() {
    for parent in [
        Transform2D::identity(),
        Transform2D::translate(73.0, 41.0) * Transform2D::scale(1.5, 1.25),
    ] {
        let mut view = view(parent);
        let local = Point::new(230.0, 106.0);
        let (x, y) = parent.transform_point(local.x, local.y);
        let event = UiEvent::pointer_move(Point::new(x, y));
        let converted = view.text_drag_point(&event).unwrap();
        assert!((converted.x - local.x).abs() < 0.001);
        assert!((converted.y - local.y).abs() < 0.001);
        let expected = view.cache["m:one"]
            .layout()
            .unwrap()
            .selection_offset(local, view.markdown_hits[0].origin)
            .unwrap();
        view.selection.as_mut().unwrap().dragging = true;
        view.selection.as_mut().unwrap().range.cursor = 0;
        let id = view.edit_target_id();
        let mut runtime = UiRuntime::new(view);
        runtime.synchronize_native_focus(id, true);
        assert!(runtime.dispatch_event(&event).consumed);
        assert_eq!(
            original(&mut runtime)
                .selection
                .as_ref()
                .unwrap()
                .range
                .cursor,
            expected
        );
        runtime.dispatch_event(&UiEvent::pointer_up(Point::new(x, y)));
        assert!(!original(&mut runtime).selection.as_ref().unwrap().dragging);
        assert!(original(&mut runtime).suppress_selection_click);
        original(&mut runtime).selection.as_mut().unwrap().dragging = true;
        runtime.synchronize_native_focus(id, false);
        assert!(!original(&mut runtime).selection.as_ref().unwrap().dragging);
        assert!(!original(&mut runtime).suppress_selection_click);
    }
}
