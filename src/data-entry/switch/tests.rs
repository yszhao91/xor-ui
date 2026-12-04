//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;

#[test]
fn switch_component_event_toggles_from_world_coordinates() {
    let mut switch = Switch::default().position(40.0, 20.0);
    switch.update_transform(&Transform2D::identity());

    assert_eq!(
        Component::handle_event(
            &mut switch,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(Point::new(52.0, 32.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(
            &mut switch,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_up(Point::new(52.0, 32.0))
        ),
        EventPropagation::Stop
    );
    assert!(switch.config.checked);
}

#[test]
fn switch_public_render_delegates_to_component_path() {
    let mut ctx = UIRenderContext::new_headless(160, 80, Theme::light());
    let mut switch = Switch::default().position(40.0, 20.0).checked(true);

    switch.render(&mut ctx);

    assert!(
        !ctx.shape_renderer.vertices.is_empty(),
        "public render should draw through the unified component path"
    );
}

#[test]
fn switch_pointer_move_before_release_preserves_press_for_click_and_up() {
    let point = Point::new(52.0, 32.0);
    for release in [UiEvent::pointer_click(point), UiEvent::pointer_up(point)] {
        let mut switch = Switch::default().position(40.0, 20.0);
        switch.update_transform(&Transform2D::identity());
        let mut ctx = crate::core::EventCtx::default();

        // Web winit 在 MouseInput Released 前发送 CursorMoved；原生抖动同样合法。
        for event in [UiEvent::pointer_down(point), UiEvent::pointer_move(point)] {
            assert_eq!(
                switch.handle_event(&mut ctx, &event),
                EventPropagation::Stop
            );
        }
        assert_eq!(switch.state, InteractionState::Active);
        assert_eq!(
            switch.handle_event(&mut ctx, &release),
            EventPropagation::Stop
        );
        assert!(switch.config.checked);
        assert_eq!(switch.state, InteractionState::Hover);

        // 已完成的按压不能因重复释放而再次翻转。
        switch.handle_event(&mut ctx, &release);
        assert!(switch.config.checked);
    }
}

#[test]
fn switch_pointer_release_outside_or_leave_cancels_press() {
    let inside = Point::new(52.0, 32.0);
    let outside = Point::new(200.0, 32.0);
    for cancellation in [
        vec![UiEvent::pointer_move(outside), UiEvent::pointer_up(outside)],
        vec![UiEvent::pointer_leave()],
    ] {
        let mut switch = Switch::default().position(40.0, 20.0);
        switch.update_transform(&Transform2D::identity());
        let mut ctx = crate::core::EventCtx::default();
        switch.handle_event(&mut ctx, &UiEvent::pointer_down(inside));
        for event in cancellation {
            switch.handle_event(&mut ctx, &event);
        }
        assert_eq!(switch.state, InteractionState::Normal);
        assert!(!switch.config.checked);

        switch.handle_event(&mut ctx, &UiEvent::pointer_move(inside));
        switch.handle_event(&mut ctx, &UiEvent::pointer_click(inside));
        assert!(!switch.config.checked, "取消的按压不能被后续 Click 复活");
    }
}

#[test]
fn switch_pointer_disabled_and_loading_reject_and_cancel_press() {
    let point = Point::new(12.0, 12.0);
    for loading in [false, true] {
        let mut switch = Switch::default();
        switch.update_transform(&Transform2D::identity());
        let mut ctx = crate::core::EventCtx::default();
        switch.handle_event(&mut ctx, &UiEvent::pointer_down(point));
        switch.config.disabled = !loading;
        switch.config.loading = loading;
        for event in [
            UiEvent::pointer_down(point),
            UiEvent::pointer_move(point),
            UiEvent::pointer_click(point),
            UiEvent::pointer_up(point),
        ] {
            assert_eq!(
                switch.handle_event(&mut ctx, &event),
                EventPropagation::Continue
            );
            assert!(!switch.config.checked);
            assert_eq!(switch.state, InteractionState::Normal);
        }

        switch.config.disabled = false;
        switch.config.loading = false;
        switch.handle_event(&mut ctx, &UiEvent::pointer_move(point));
        switch.handle_event(&mut ctx, &UiEvent::pointer_click(point));
        assert!(!switch.config.checked, "恢复可用状态不能恢复旧按压");
    }
}
