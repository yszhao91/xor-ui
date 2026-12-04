//! 原十二方向、1像素基边和Overlay保持原所有者；只新增三点外观合同。
use super::*;
use crate::core::Transform2D;

fn close(left: f32, right: f32) {
    assert!((left - right).abs() < 0.01, "{left} != {right}");
}

#[test]
fn tooltip_triangle_twelve_placements_keep_original_aabb_and_base_overlap() {
    use TooltipPlacement::*;
    for placement in [
        Top,
        Left,
        Right,
        Bottom,
        TopLeft,
        TopRight,
        BottomLeft,
        BottomRight,
        LeftTop,
        LeftBottom,
        RightTop,
        RightBottom,
    ] {
        let mut tooltip = Tooltip::new("", "原字体与原弹层位置")
            .popup_only()
            .placement(placement)
            .position(200., 160.)
            .size(28., 40.);
        tooltip.update_transform(&Transform2D::identity());
        let popup = tooltip.tooltip_rect();
        let original_overlay = tooltip.overlay_bounds();
        let arrow = tooltip.arrow_rect(popup);
        let [tip, first, second] = tooltip
            .arrow_triangle(popup, tooltip.resolved_popup().1)
            .unwrap();
        assert_eq!(tooltip.resolved_popup().1, placement);
        assert_eq!(tooltip.tooltip_rect(), popup);
        assert_eq!(tooltip.overlay_bounds(), original_overlay);
        assert!(
            [tip, first, second]
                .into_iter()
                .all(|point| arrow.contains(point))
        );
        let twice_area =
            (first.x - tip.x) * (second.y - tip.y) - (first.y - tip.y) * (second.x - tip.x);
        close(twice_area, arrow.width * arrow.height);
        assert!(twice_area > 0., "固定索引绕序必须一致，不能退化或反向");
        match placement {
            Right | RightTop | RightBottom => {
                assert!(tip.x < first.x && tip.y > first.y && tip.y < second.y);
                close(first.x, second.x);
                close(first.x, popup.x + 1.);
                close(tip.x, popup.x - 7.);
            }
            Left | LeftTop | LeftBottom => {
                assert!(tip.x > first.x && tip.y < first.y && tip.y > second.y);
                close(first.x, second.x);
                close(first.x, popup.right() - 1.);
                close(tip.x, popup.right() + 7.);
            }
            Top | TopLeft | TopRight => {
                assert!(tip.y > first.y && tip.x > first.x && tip.x < second.x);
                close(first.y, second.y);
                close(first.y, popup.bottom() - 1.);
                close(tip.y, popup.bottom() + 7.);
            }
            Bottom | BottomLeft | BottomRight => {
                assert!(tip.y < first.y && tip.x < first.x && tip.x > second.x);
                close(first.y, second.y);
                close(first.y, popup.y + 1.);
                close(tip.y, popup.y - 7.);
            }
        }
        assert!(
            tooltip
                .arrow_triangle(Rect::new(0., 0., 0., 0.), placement)
                .is_none()
        );
    }
}

#[test]
fn tooltip_triangle_keeps_original_overlay_and_real_runtime_close_contract() {
    let mut tooltip = Tooltip::new("", "真实弹层作者")
        .placement(TooltipPlacement::Right)
        .trigger(TooltipTrigger::Click)
        .position(80., 80.)
        .size(28., 40.);
    tooltip.update_transform(&Transform2D::identity());
    let popup = tooltip.tooltip_rect();
    let expected = Rect::new(80., 80., 28. + TOOLTIP_GAP + popup.width, 40.);
    assert_eq!(tooltip.overlay_bounds(), expected);
    let mut runtime = crate::UiRuntime::new(tooltip);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(90., 90.)));
    assert_eq!(runtime.overlays().len(), 1);
    assert_eq!(runtime.overlays()[0].bounds, expected);
    let mut ctx = UIRenderContext::new_headless(640, 320, crate::editor_light_theme());
    runtime.render(&mut ctx);
    {
        let owner = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Tooltip>()
            .unwrap();
        assert_eq!(owner.tooltip_rect(), popup);
        assert_eq!(owner.overlay_bounds(), expected);
        assert!(owner.is_inside_interactive_area(Point::new(popup.x + 12., popup.y + 15.)));
        assert!(
            owner
                .arrow_triangle(popup, owner.resolved_popup().1)
                .is_some()
        );
    }
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(600., 300.)));
    assert!(runtime.overlays().is_empty());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(90., 90.)));
    assert_eq!(runtime.overlays().len(), 1);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn tooltip_triangle_uses_resolved_direction_after_original_viewport_flip() {
    for scale in [1., 1.25, 1.5, 2.] {
        let mut ctx = UIRenderContext::new_headless_with_scale_factor(
            160,
            100,
            scale,
            crate::editor_dark_theme(),
        );
        let mut tooltip = Tooltip::new("", "边缘提示内容".repeat(30))
            .position(4., 4.)
            .size(30., 16.)
            .popup_only();
        tooltip.set_open(true);
        tooltip.update_transform(&Transform2D::identity());
        Component::render(&mut tooltip, &mut ctx);
        assert_eq!(tooltip.resolved_popup().1, TooltipPlacement::Bottom);
        let popup = tooltip.tooltip_rect();
        let [tip, first, second] = tooltip
            .arrow_triangle(popup, tooltip.resolved_popup().1)
            .unwrap();
        assert!(
            tip.y < first.y && tip.y < second.y,
            "必须跟随真实翻转，不能按配置Top画反"
        );
        let world = tooltip.transform.local_rect_to_world(popup);
        assert!(world.x >= 0. && world.y >= 0.);
        assert!(world.right() <= 160.01 && world.bottom() <= 100.01);
        assert!(ctx.current_clip().is_none());
    }
}
