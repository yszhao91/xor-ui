//! 原Toolbar换焦点身份保尾屏障，由真实Runtime重新注册，不直接清FocusManager。
use super::*;

#[test]
fn toolbar_activation_renew_identity_preserves_tail_and_requires_real_new_focus() {
    let mut runtime = fixture();
    let original = point(&mut runtime, "old");
    assert_real_down(&mut runtime, original);
    let old = runtime.focused().unwrap();
    toolbar(&mut runtime).renew_interaction_identity();
    let next = toolbar(&mut runtime).focus_id();
    assert_ne!(next, old);
    reordered(&mut runtime);
    runtime.synchronize();
    assert_ne!(runtime.focused(), Some(old));
    assert!(dispatch(&mut runtime, UiEvent::key_down(KeyCode::Enter)).is_none());
    assert!(dispatch(&mut runtime, UiEvent::pointer_up(original)).is_none());
    assert!(dispatch(&mut runtime, UiEvent::pointer_click(original)).is_none());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert_eq!(runtime.focused(), Some(next), "新目标仍由原Tab导航可达");
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    assert_eq!(
        dispatch(&mut runtime, UiEvent::key_down(KeyCode::Enter)).as_deref(),
        Some("new")
    );
    let mut repeat = crate::KeyboardEvent::new(KeyCode::Enter, crate::KeyboardEventType::Down);
    repeat.repeat = true;
    assert!(dispatch(&mut runtime, UiEvent::Keyboard(repeat)).is_none());
    assert!(dispatch(&mut runtime, UiEvent::key_up(KeyCode::Enter)).is_none());
}
