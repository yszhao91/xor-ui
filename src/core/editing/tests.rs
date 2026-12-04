//! 包装控件复用同一焦点身份时，必须同时转发文字准入而非退回场景。
use super::*;
use crate::{
    ClipboardCommand, InputNumber, InputPassword, InputSearch, InputWithAddOns, Point, UiRuntime,
};
fn verify<T: Component + 'static>(component: T, password: bool) {
    let mut runtime = UiRuntime::new(component);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(12., 12.)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(12., 12.)));
    let id = runtime.focused().expect("原包装输入焦点");
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("123")));
    let state = state_for_target(runtime.root_mut(), id).expect("包装输入必须转发文字所有权");
    assert_eq!(state.undo, !password);
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    let copy = runtime.dispatch_event(&UiEvent::Edit(EditCommand::Copy));
    if password {
        assert!(copy.clipboard_commands.is_empty());
    } else {
        assert_eq!(
            copy.clipboard_commands,
            vec![ClipboardCommand::Write("123".into())]
        );
    }
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
    assert_eq!(
        state_for_target(runtime.root_mut(), id).unwrap().redo,
        !password
    );
}
#[test]
fn all_forwarding_input_wrappers_keep_original_edit_owner_and_password_isolation() {
    verify(InputNumber::new(), false);
    verify(InputSearch::new(), false);
    verify(InputPassword::new(), true);
    verify(InputWithAddOns::new(), false);
}
