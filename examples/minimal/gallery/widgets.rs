//! 演示装配小工具；布局、文字、按钮行为全部由公开组件实现。
use std::sync::{Arc, Mutex};
use xor_ui::{Button, ButtonConfig, Dimension, FlexDirection, FlexWrap, HBox, TypographyText};

#[derive(Default)]
pub(super) struct Actions {
    pub clicks: u32,
    pub open_modal: bool,
    pub last: String,
}
pub(super) type SharedActions = Arc<Mutex<Actions>>;

pub(super) fn label(text: &str) -> TypographyText {
    TypographyText::new(text)
        .font_size(15.0)
        .with_size(900.0, 26.0)
}
pub(super) fn row() -> HBox {
    HBox::new(Dimension::Percent(100.0), Dimension::Auto)
        .direction(FlexDirection::Row)
        .flex_wrap(FlexWrap::Wrap)
        .gap(16.0)
}
pub(super) fn action_button(text: &'static str, actions: &SharedActions, modal: bool) -> Button {
    let actions = actions.clone();
    Button::new(ButtonConfig::new(text).on_click(move || {
        let mut actions = actions.lock().expect("演示动作锁");
        actions.clicks += 1;
        actions.open_modal |= modal;
        actions.last = text.into();
    }))
    .size(180.0, 34.0)
}
