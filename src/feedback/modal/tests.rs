//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{UiRuntime, theme::Theme};

fn runtime_modal(runtime: &mut UiRuntime) -> &mut Modal {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Modal>()
        .expect("modal runtime root")
}

fn render_modal(modal: &mut Modal) {
    modal.size = (640.0, 480.0);
    let mut ctx = UIRenderContext::new_headless(640, 480, Theme::light());
    Component::render(modal, &mut ctx);
}

fn center(rect: Rect) -> (f32, f32) {
    (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

#[test]
fn modal_renders_mask_and_dialog_on_a_real_render_layer() {
    let mut modal = Modal::new(ModalConfig {
        title: "Confirm".to_string(),
        content: "Save changes?".to_string(),
        centered: true,
        mask: true,
        ..ModalConfig::default()
    });
    modal.set_open(true);
    let mut ctx = UIRenderContext::new_headless(640, 480, Theme::light());

    modal.size = (640.0, 480.0);
    Component::render(&mut modal, &mut ctx);

    let segments = ctx.ordered_render_segments();
    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0].z_index, ModalConfig::default().z_index);
    assert!(
        ctx.text_occlusion_rects.is_empty(),
        "modal layering must not delete or suppress glyph batches"
    );
    assert!(modal.mask_rect.is_some());
    assert!(modal.modal_rect.is_some());
}

#[test]
fn loading_blocks_ok_click_and_enter() {
    let mut modal = Modal::new(ModalConfig {
        title: "Confirm".to_string(),
        content: "Save changes?".to_string(),
        confirm_loading: true,
        ..ModalConfig::default()
    });
    modal.set_open(true);
    render_modal(&mut modal);

    let ok = modal.ok_button_rect.expect("ok button rect");
    let (x, y) = center(ok);
    assert_eq!(modal.handle_mouse_click(x, y), ModalAction::None);
    assert_eq!(modal.handle_keyboard(KeyCode::Enter), ModalAction::None);

    modal.set_confirm_loading(false);
    assert_eq!(modal.handle_mouse_click(x, y), ModalAction::Ok);
    assert_eq!(modal.handle_keyboard(KeyCode::Enter), ModalAction::Ok);
}

#[test]
fn runtime_owns_modal_outside_click_policy() {
    let mut modal = Modal::new(ModalConfig {
        title: "Mask".to_string(),
        content: "Click outside".to_string(),
        mask_closable: true,
        centered: true,
        ..ModalConfig::default()
    });
    modal.set_open(true);
    modal.size = (640.0, 480.0);
    let mut runtime = UiRuntime::new(modal);

    let modal_rect = runtime_modal(&mut runtime).dialog_rect();
    let (inside_x, inside_y) = center(modal_rect);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(inside_x, inside_y)));
    assert!(runtime_modal(&mut runtime).is_open());

    let outcome = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(8.0, 8.0)));
    assert!(outcome.consumed);
    assert!(!runtime_modal(&mut runtime).is_open());
}

#[test]
fn runtime_routes_captured_pointer_to_a_draggable_non_focusable_modal() {
    let mut modal = Modal::new(ModalConfig {
        title: "Drag".to_string(),
        centered: true,
        ..ModalConfig::default()
    });
    modal.set_open(true);
    modal.size = (640.0, 480.0);
    let mut runtime = UiRuntime::new(modal);
    let initial = runtime_modal(&mut runtime).dialog_rect();
    let start = Point::new(initial.x + 24.0, initial.y + 24.0);
    runtime.dispatch_event(&UiEvent::pointer_down(start));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        start.x + 40.0,
        start.y + 48.0,
    )));
    let moved = runtime_modal(&mut runtime).dialog_rect();
    assert_eq!(moved.x, initial.x + 40.0);
    assert_eq!(moved.y, initial.y + 48.0);

    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        start.x + 40.0,
        start.y + 48.0,
    )));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        start.x + 120.0,
        start.y + 90.0,
    )));
    assert_eq!(runtime_modal(&mut runtime).dialog_rect(), moved);
}

#[test]
fn custom_footer_tracks_hover_and_clicks_enabled_buttons() {
    let mut modal = Modal::new(ModalConfig {
        title: "Custom".to_string(),
        content: "Custom footer".to_string(),
        footer: Some(ModalFooter::Custom(vec![
            FooterButton {
                text: "Disabled".to_string(),
                button_type: ButtonType::Default,
                loading: false,
                disabled: true,
            },
            FooterButton {
                text: "Apply".to_string(),
                button_type: ButtonType::Primary,
                loading: false,
                disabled: false,
            },
        ])),
        ..ModalConfig::default()
    });
    modal.set_open(true);
    render_modal(&mut modal);

    let disabled = modal.custom_button_rects[0];
    let enabled = modal.custom_button_rects[1];
    let (disabled_x, disabled_y) = center(disabled);
    let (enabled_x, enabled_y) = center(enabled);

    assert_eq!(
        modal.handle_mouse_click(disabled_x, disabled_y),
        ModalAction::None
    );
    assert_eq!(
        modal.handle_mouse_click(enabled_x, enabled_y),
        ModalAction::Custom(1)
    );

    modal.handle_mouse_move(enabled_x, enabled_y);
    assert_eq!(modal.hover_custom_buttons, vec![false, true]);
}

#[test]
fn close_button_and_runtime_escape_respect_configuration() {
    let mut modal = Modal::new(ModalConfig {
        title: "Closable".to_string(),
        content: "Close me".to_string(),
        closable: true,
        keyboard: true,
        ..ModalConfig::default()
    });
    modal.set_open(true);
    render_modal(&mut modal);

    let close = modal.close_button_rect.expect("close rect");
    let (x, y) = center(close);
    assert_eq!(modal.handle_mouse_click(x, y), ModalAction::Close);

    modal.config.closable = false;
    assert_eq!(modal.handle_mouse_click(x, y), ModalAction::None);

    modal.set_open(false);
    assert_eq!(modal.handle_mouse_click(x, y), ModalAction::None);
    assert_eq!(modal.handle_keyboard(KeyCode::Enter), ModalAction::None);

    let mut modal = Modal::new(ModalConfig {
        keyboard: true,
        ..ModalConfig::default()
    });
    modal.set_open(true);
    let mut runtime = UiRuntime::new(modal);
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Escape))
            .consumed
    );
    assert!(!runtime_modal(&mut runtime).is_open());

    let mut modal = Modal::new(ModalConfig {
        keyboard: false,
        ..ModalConfig::default()
    });
    modal.set_open(true);
    let mut runtime = UiRuntime::new(modal);
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Escape))
            .consumed
    );
    assert!(runtime_modal(&mut runtime).is_open());
}
