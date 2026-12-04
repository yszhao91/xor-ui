//! 取消后无pressed的Up不能覆盖已完成屏障，下一freshDown仍正常。
use super::*;

#[test]
fn toolbar_activation_cancel_before_up_or_native_click_keeps_tail_silent() {
    for with_up in [false, true] {
        let mut runtime = fixture();
        let original = point(&mut runtime, "old");
        assert_real_down(&mut runtime, original);
        assert!(toolbar(&mut runtime).cancel_pending_activation());
        reordered(&mut runtime);
        if with_up {
            assert!(dispatch(&mut runtime, UiEvent::pointer_up(original)).is_none());
        }
        assert!(dispatch(&mut runtime, UiEvent::pointer_click(original)).is_none());
        assert_eq!(full(&mut runtime, original), ["new"]);
    }
}

#[test]
fn toolbar_activation_cancel_after_up_does_not_erase_completed_tail_barrier() {
    let mut runtime = fixture();
    let original = point(&mut runtime, "old");
    assert_real_down(&mut runtime, original);
    assert_eq!(
        dispatch(&mut runtime, UiEvent::pointer_up(original)).as_deref(),
        Some("old")
    );
    assert!(
        !toolbar(&mut runtime).cancel_pending_activation(),
        "收据已取走但尾屏障仍必须存在"
    );
    reordered(&mut runtime);
    assert!(dispatch(&mut runtime, UiEvent::pointer_up(original)).is_none());
    assert!(dispatch(&mut runtime, UiEvent::pointer_click(original)).is_none());
    assert_eq!(full(&mut runtime, original), ["new"]);
}

#[test]
fn toolbar_activation_runtime_leave_or_unfocused_keeps_original_cancelled_tail() {
    for unfocused in [false, true] {
        let mut runtime = fixture();
        let original = point(&mut runtime, "old");
        assert_real_down(&mut runtime, original);
        let event = if unfocused {
            UiEvent::Window(crate::WindowEvent::Unfocused)
        } else {
            UiEvent::pointer(original, crate::PointerButton::Left, PointerPhase::Leave)
        };
        assert!(dispatch(&mut runtime, event).is_none());
        reordered(&mut runtime);
        assert!(dispatch(&mut runtime, UiEvent::pointer_up(original)).is_none());
        assert!(dispatch(&mut runtime, UiEvent::pointer_click(original)).is_none());
        assert_eq!(full(&mut runtime, original), ["new"]);
    }
}

#[test]
fn toolbar_activation_escape_cancels_the_whole_pointer_gesture() {
    let mut runtime = fixture();
    let original = point(&mut runtime, "old");
    assert_real_down(&mut runtime, original);
    assert!(dispatch(&mut runtime, UiEvent::key_down(KeyCode::Escape)).is_none());
    reordered(&mut runtime);
    assert!(dispatch(&mut runtime, UiEvent::pointer_up(original)).is_none());
    assert!(dispatch(&mut runtime, UiEvent::pointer_click(original)).is_none());
    assert_eq!(full(&mut runtime, original), ["new"]);
}
