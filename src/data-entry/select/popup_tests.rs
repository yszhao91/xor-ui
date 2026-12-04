//! Select真实弹层窗口避让、字形边界、全部选项滚动与取消合同。
use super::*;

#[test]
fn select_render_uses_logical_window_for_bottom_edge_at_each_dpi() {
    for scale in [1.0, 1.5, 2.0] {
        let mut select = Select::new(SelectConfig::new().options(vec![
            SelectOption::new("a", "甲"),
            SelectOption::new("b", "乙"),
        ]))
        .position(100.0, 140.0);
        select.update_transform(&crate::core::Transform2D::identity());
        let mut ctx = UIRenderContext::new_headless_with_scale_factor(
            240,
            180,
            scale,
            crate::core::Theme::light(),
        );
        Component::render(&mut select, &mut ctx);
        assert_eq!(select.popup_viewport, Some((240.0, 180.0)));
        select.open_popup(&mut crate::core::EventCtx::default());
        Component::render(&mut select, &mut ctx);
        let rect = select
            .transform
            .local_rect_to_world(select.dropdown_bounds());
        assert!(rect.bottom() <= 180.0 && rect.right() <= 240.0);
        assert!(rect.y < 140.0, "底部下拉必须向上避让");
    }
}
use crate::core::renderer::GlyphInfo;
use crate::core::{Theme, WheelEvent, WheelType};

fn many_options() -> Vec<SelectOption> {
    (0..20)
        .map(|index| SelectOption::new(index.to_string(), "P".repeat(80)))
        .collect()
}

#[test]
fn select_popup_geometry_clips_nested_text_and_mouse_reaches_last_option() {
    let mut select = Select::new(SelectConfig::new().options(many_options()).placeholder("G"))
        .size(80.0, 22.0)
        .position(140.0, 144.0)
        .open(true);
    select.update_transform(&Transform2D::translate(10.0, 12.0));
    select.set_popup_viewport(240.0, 180.0);
    assert_eq!(select.local_bounds().height, 22.0);
    let mut ctx = UIRenderContext::new_headless_with_scale_factor(240, 180, 1.5, Theme::light());
    for ch in ['P', '…'] {
        ctx.text_renderer.insert_test_glyph(
            ch,
            GlyphInfo {
                uv: [0.1, 0.1, 0.03, 0.03],
                offset_x: 0.0,
                offset_y: 0.0,
                width: 40.0,
                height: 30.0,
                is_color: false,
            },
        );
    }
    ctx.push_transform(10.0, 12.0);
    ctx.push_clip(Rect::new(138.0, 142.0, 84.0, 26.0));
    let clips = ctx.clip_stack.clone();
    Component::render(&mut select, &mut ctx);
    assert_eq!(ctx.clip_stack, clips, "弹层结束后须恢复父裁剪");
    let popup = select
        .transform
        .local_rect_to_world(select.dropdown_bounds());
    let control = select
        .transform
        .local_rect_to_world(select.control_bounds());
    assert!(popup.x >= 4.0 && popup.right() <= 236.01 && popup.y >= 4.0);
    assert!(popup.bottom() < control.y, "底部空间不足时向上展开");
    assert!(
        !ctx.text_renderer.data.vertices.is_empty(),
        "必须检验实际字形"
    );
    for vertex in &ctx.text_renderer.data.vertices {
        let [x, y] = vertex.position;
        assert!(x >= popup.x + 12.0 - 0.001 && x <= popup.right() - 36.0 + 0.001);
        assert!(y >= popup.y - 0.001 && y <= popup.bottom() + 0.001);
    }
    let mut event_ctx = EventCtx::default();
    let center = Point::new(popup.x + 20.0, popup.y + popup.height / 2.0);
    assert!(select.popup_contains_world_point(center));
    assert_eq!(
        Component::handle_event(
            &mut select,
            &mut event_ctx,
            &UiEvent::Wheel(WheelEvent {
                modifiers: Default::default(),
                delta_x: 0.0,
                delta_y: -1000.0,
                wheel_type: WheelType::Line,
                position: center,
            })
        ),
        EventPropagation::Stop
    );
    assert_eq!(select.visible_option_indices().last(), Some(&19));
    let last_y = select.dropdown_y()
        + (select.visible_option_indices().len() - 1) as f32 * OPTION_HEIGHT
        + 16.0;
    let (x, y) = select
        .transform
        .local_to_world(select.dropdown_bounds().x + 16.0, last_y);
    let point = Point::new(x, y);
    assert_eq!(
        Component::handle_event(&mut select, &mut event_ctx, &UiEvent::pointer_down(point)),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(&mut select, &mut event_ctx, &UiEvent::pointer_click(point)),
        EventPropagation::Stop
    );
    assert_eq!(select.selected_value(), Some("19"));
    assert!(!select.is_open);
}

#[test]
fn select_popup_keyboard_visits_all_rows_and_escape_blur_cancel_preserve_value() {
    let select = Select::new(
        SelectConfig::new()
            .options(many_options())
            .show_search(true),
    )
    .value("2");
    let mut runtime = crate::core::UiRuntime::new(select);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(10.0, 10.0)));
    let mut render = UIRenderContext::new_headless(400, 400, Theme::light());
    for (key, expected_hover) in [(KeyCode::Down, 3), (KeyCode::Up, 2)] {
        // 真正完成一帧后清掉旧重绘请求，避免用打开弹层的请求掩盖键盘缺失的请求。
        runtime.render(&mut render);
        let outcome = runtime.dispatch_event(&UiEvent::key_down(key));
        assert!(outcome.consumed);
        assert!(outcome.redraw_requested, "{key:?}导航必须立即刷新候选高亮");
        let select = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Select>()
            .unwrap();
        assert_eq!(select.hovered_index, Some(expected_hover));
        assert!(select.is_open);
        assert_eq!(select.selected_value(), Some("2"), "导航不能提前提交作者值");
    }
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    let select = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Select>()
        .unwrap();
    assert_eq!(select.hovered_index, Some(19));
    assert_eq!(select.visible_option_indices().last(), Some(&19));
    assert_eq!(
        select.selected_value(),
        Some("2"),
        "仅浏览选项不得修改作者值"
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    let select = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Select>()
        .unwrap();
    assert_eq!(select.selected_value(), Some("19"));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(10.0, 10.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.overlays().is_empty());
    let select = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Select>()
        .unwrap();
    assert_eq!(select.selected_value(), Some("19"));
    let mut ctx = EventCtx::default();
    select.open_popup(&mut ctx);
    let target_id = select.id().to_string();
    Component::handle_event(
        select,
        &mut ctx,
        &UiEvent::Blur(crate::core::BlurEvent { target_id }),
    );
    assert!(!select.is_open);
    select.open_popup(&mut ctx);
    Component::cancel_pointer_interaction(select, &mut ctx);
    assert!(!select.is_open);
    assert_eq!(select.selected_value(), Some("19"));
    let serialized = serde_json::to_value(&*select).unwrap();
    assert!(
        serialized.get("popup_scroll_row").is_none() && serialized.get("popup_viewport").is_none()
    );
    assert_eq!(serialized["selected_indices"], serde_json::json!([19]));
}
