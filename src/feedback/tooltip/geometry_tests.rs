//! 实际字体宽度、十二种放置和裁剪正文共享气泡几何。
use super::*;
use crate::core::renderer::GlyphInfo;
use crate::core::{Theme, Transform2D};

#[test]
fn chinese_english_and_long_titles_use_real_default_font_geometry() {
    let ctx = UIRenderContext::new_headless(640, 480, Theme::light());
    for title in [
        "选择圆心和圆周点绘制圆".to_string(),
        "Choose the center and circumference".to_string(),
        "高质量材质与场景工具".repeat(40),
    ] {
        let tooltip = Tooltip::new("", &title);
        assert!(std::rc::Rc::ptr_eq(
            tooltip.fonts.as_ref().unwrap(),
            ctx.text_renderer.font_system.as_ref().unwrap()
        ));
        let expected = (ctx.measure_text(&title, TOOLTIP_FONT_SIZE) + TOOLTIP_PADDING_X * 2.0)
            .clamp(44.0, TOOLTIP_MAX_WIDTH);
        assert_eq!(tooltip.tooltip_size(), (expected, TOOLTIP_HEIGHT));
        let fitted = crate::core::text_fit::fit_text(
            &ctx,
            &title,
            expected - TOOLTIP_PADDING_X * 2.0,
            TOOLTIP_FONT_SIZE,
        );
        assert!(ctx.measure_text(&fitted, TOOLTIP_FONT_SIZE) <= expected - TOOLTIP_PADDING_X * 2.0);
        if expected == TOOLTIP_MAX_WIDTH {
            assert!(fitted.ends_with('…'));
        } else {
            assert_eq!(fitted, title);
        }
    }
}

#[test]
fn explicitly_assembled_font_owner_remains_authoritative_for_render_and_hit() {
    let fonts = std::rc::Rc::new(crate::core::FontSystem::new().unwrap());
    let mut ctx = UIRenderContext::new_headless(640, 480, Theme::light());
    ctx.text_renderer.font_system = Some(fonts.clone());
    let mut tooltip = Tooltip::new("", "自定义装配字体的文字提示").popup_only();
    tooltip.set_open(true);
    Component::render(&mut tooltip, &mut ctx);
    assert!(std::rc::Rc::ptr_eq(tooltip.fonts.as_ref().unwrap(), &fonts));
    assert!(std::rc::Rc::ptr_eq(
        ctx.text_renderer.font_system.as_ref().unwrap(),
        &fonts
    ));
    assert_eq!(
        tooltip.tooltip_size().0,
        (fonts
            .shape_text(&tooltip.config.title, TOOLTIP_FONT_SIZE)
            .width
            + 24.0)
            .clamp(44.0, TOOLTIP_MAX_WIDTH)
    );
}

#[test]
fn measured_popup_hit_and_registered_overlay_match_every_placement() {
    for placement in [
        TooltipPlacement::Top,
        TooltipPlacement::Bottom,
        TooltipPlacement::Left,
        TooltipPlacement::Right,
        TooltipPlacement::TopLeft,
        TooltipPlacement::TopRight,
        TooltipPlacement::BottomLeft,
        TooltipPlacement::BottomRight,
        TooltipPlacement::LeftTop,
        TooltipPlacement::LeftBottom,
        TooltipPlacement::RightTop,
        TooltipPlacement::RightBottom,
    ] {
        let mut tooltip = Tooltip::new("Circle", "选择圆心和圆周点绘制圆")
            .placement(placement)
            .trigger(TooltipTrigger::Click)
            .position(200.0, 160.0);
        tooltip.update_transform(&Transform2D::identity());
        let popup = tooltip.tooltip_rect();
        let bounds = tooltip.overlay_bounds();
        let mut runtime = crate::UiRuntime::new(tooltip);
        runtime.dispatch_event(&UiEvent::pointer_click(Point::new(210.0, 170.0)));
        assert_eq!(runtime.overlays().len(), 1);
        assert_eq!(runtime.overlays()[0].bounds, bounds);
        let component = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Tooltip>()
            .unwrap();
        assert_eq!(component.tooltip_rect(), popup);
        assert!(component.is_inside_interactive_area(Point::new(
            popup.x + popup.width / 2.0,
            popup.y + popup.height / 2.0
        )));
    }
}

#[test]
fn popup_text_uses_actual_raster_geometry_inside_padding_at_each_dpi() {
    for scale in [1.0, 1.5, 2.0] {
        let mut ctx =
            UIRenderContext::new_headless_with_scale_factor(640, 480, scale, Theme::light());
        let mut tooltip = Tooltip::new("", "选择圆心和圆周点绘制圆及其他生产工具".repeat(20))
            .popup_only()
            .placement(TooltipPlacement::Bottom)
            .position(220.0, 80.0);
        tooltip.set_open(true);
        let popup = tooltip.tooltip_rect();
        let fitted = crate::core::text_fit::fit_text(
            &ctx,
            &tooltip.config.title,
            popup.width - TOOLTIP_PADDING_X * 2.0,
            TOOLTIP_FONT_SIZE,
        );
        let fonts = ctx.text_renderer.font_system.as_ref().unwrap().clone();
        // 无GPU上下文仍注入实际Swash字形度量，验证生成几何，不用近似字符宽。
        for glyph in &fonts
            .shape_text_at_scale(&fitted, TOOLTIP_FONT_SIZE, scale)
            .glyphs
        {
            if let Some(raster) = fonts.rasterize(glyph) {
                ctx.text_renderer.glyph_cache.insert(
                    glyph.cache_key,
                    GlyphInfo {
                        uv: [0.0, 0.0, 1.0, 1.0],
                        offset_x: raster.offset_x as f32,
                        offset_y: raster.offset_y as f32,
                        width: raster.width as f32,
                        height: raster.height as f32,
                        is_color: raster.is_color,
                    },
                );
            }
        }
        Component::render(&mut tooltip, &mut ctx);
        assert!(!ctx.text_renderer.data.vertices.is_empty());
        let popup = tooltip.tooltip_rect();
        let left = 220.0 + popup.x + TOOLTIP_PADDING_X;
        let right = 220.0 + popup.right() - TOOLTIP_PADDING_X;
        for vertex in &ctx.text_renderer.data.vertices {
            assert!(vertex.position[0] >= left - 0.01 && vertex.position[0] <= right + 0.01);
            assert!(
                vertex.position[1] >= 80.0 + popup.y - 0.01
                    && vertex.position[1] <= 80.0 + popup.bottom() + 0.01
            );
        }
        assert!(ctx.current_clip().is_none());
    }
}

#[test]
fn tooltip_flips_at_window_edge_and_shrinks_inside_nested_transform() {
    let mut ctx = UIRenderContext::new_headless_with_scale_factor(160, 100, 2.0, Theme::light());
    let mut tooltip = Tooltip::new("", "边缘提示内容".repeat(30))
        .position(4.0, 4.0)
        .size(30.0, 16.0)
        .popup_only();
    tooltip.set_open(true);
    Component::render(&mut tooltip, &mut ctx);
    assert_eq!(tooltip.resolved_popup().1, TooltipPlacement::Bottom);
    let popup = tooltip
        .transform
        .local_rect_to_world(tooltip.tooltip_rect());
    assert!(popup.x >= 0.0 && popup.y >= 0.0);
    assert!(popup.right() <= 160.01 && popup.bottom() <= 100.01);
    tooltip.transform.local_transform =
        Transform2D::translate(140.0, 85.0) * Transform2D::scale(1.5, 1.5);
    Component::render(&mut tooltip, &mut ctx);
    let popup = tooltip
        .transform
        .local_rect_to_world(tooltip.tooltip_rect());
    assert!(popup.x >= 0.0 && popup.y >= 0.0);
    assert!(popup.right() <= 160.01 && popup.bottom() <= 100.01);
}
