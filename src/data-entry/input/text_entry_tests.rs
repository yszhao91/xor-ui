use super::*;
use crate::core::component::Component;
use crate::core::interaction::{ClipboardEvent, ImeEvent, KeyboardEvent, KeyboardEventType};
use crate::core::transform::Transform2D;

fn focused_runtime() -> crate::core::UiRuntime {
    let mut input = Input::new(InputConfig::new()).size(640.0, 32.0);
    input.update_transform(&Transform2D::identity());
    let mut runtime = crate::core::UiRuntime::new(input);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(8.0, 12.0)));
    runtime
}

fn input_value(runtime: &mut crate::core::UiRuntime) -> String {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Input>()
        .expect("input root")
        .value()
        .to_string()
}

#[test]
fn global_text_path_accepts_ascii_punctuation_unicode_ime_space_and_paste() {
    let mut runtime = focused_runtime();

    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Enabled));
    runtime.dispatch_event(&UiEvent::Text(crate::core::TextEvent::new(
        "alpha-1/β!?@#￥%…",
    )));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Space));
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit(
        "zhongwen".to_string(),
        Some(8),
    )));

    // 组合期间导航键和编辑器快捷键都由全局 IME 会话截获。
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Left))
            .consumed
    );
    assert_eq!(input_value(&mut runtime), "alpha-1/β!?@#￥%… ");

    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Commit(
        "中文🚀e\u{301}".to_string(),
    )));
    runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(
        " 路径/材质.mat".to_string(),
    )));

    assert_eq!(
        input_value(&mut runtime),
        "alpha-1/β!?@#￥%… 中文🚀e\u{301} 路径/材质.mat"
    );
}

#[test]
fn named_space_is_inserted_without_stealing_system_ime_shortcut() {
    let mut input = Input::new(InputConfig::new());
    input.update_transform(&Transform2D::identity());
    let mut ctx = crate::core::EventCtx::default();
    Component::handle_event(
        &mut input,
        &mut ctx,
        &UiEvent::pointer_down(Point::new(8.0, 12.0)),
    );
    Component::handle_event(&mut input, &mut ctx, &UiEvent::Ime(ImeEvent::Enabled));

    assert_eq!(
        Component::handle_event(&mut input, &mut ctx, &UiEvent::key_down(KeyCode::Space)),
        EventPropagation::Stop
    );
    assert_eq!(input.value(), " ");

    assert_eq!(
        Component::handle_event(
            &mut input,
            &mut ctx,
            &UiEvent::Keyboard(KeyboardEvent {
                key: KeyCode::Space,
                event_type: KeyboardEventType::Down,
                ctrl: true,
                shift: false,
                alt: false,
                meta: false,
                repeat: false,
            }),
        ),
        EventPropagation::Continue
    );
    assert_eq!(input.value(), " ");
}
