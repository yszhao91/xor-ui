//! 稳定Alert的实际尺寸、裁剪、关闭命中和原serde合同。
use super::*;
use crate::core::{Theme, Transform2D, UiRuntime};

#[test]
fn alert_style_size_controls_render_layout_and_world_hit_geometry() {
    let mut alert = Alert::new(
        AlertConfig::new("错误")
            .description("详细原因")
            .closable(true)
            .style(AlertStyle::new().width(240.0).height(56.0).font_size(12.0)),
    )
    .position(30.0, 40.0)
    .size(80.0, 24.0);
    alert.update_transform(&Transform2D::identity());
    assert_eq!(alert.local_bounds(), Rect::new(0.0, 0.0, 240.0, 56.0));
    assert_eq!(alert.get_world_bounds(), Rect::new(30.0, 40.0, 240.0, 56.0));
    let close = alert.alert_layout().close.unwrap();
    let point = Point::new(
        30.0 + close.x + close.width * 0.5,
        40.0 + close.y + close.height * 0.5,
    );
    let mut runtime = UiRuntime::new(alert);
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(outcome.redraw_requested);
    assert!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Alert>()
            .unwrap()
            .is_closed()
    );
}

#[test]
fn long_path_and_description_fit_separate_rows_and_restore_ancestor_clip() {
    for theme in [Theme::light(), Theme::dark()] {
        let mut ctx = UIRenderContext::new_headless(500, 300, theme);
        let mut alert = Alert::error(format!("导入失败 C:/Projects/{}", "超长目录/".repeat(100)))
            .size(240.0, 56.0)
            .position(20.0, 25.0);
        alert.config.description =
            Some("检查源文件、格式或权限；完整错误请查看控制台。".repeat(50));
        alert.config.closable = true;
        let layout = alert.alert_layout();
        let description = layout.description.unwrap();
        assert!(layout.message.bottom() <= description.y);
        assert!(layout.message.right() <= layout.close.unwrap().x);
        let header = crate::core::text_fit::fit_text(
            &ctx,
            &alert.config.message,
            layout.message.width,
            layout.font_size,
        );
        let details = crate::core::text_fit::fit_text(
            &ctx,
            alert.config.description.as_deref().unwrap(),
            description.width,
            layout.font_size * 0.85,
        );
        assert!(!header.is_empty() && !details.is_empty());
        assert!(ctx.measure_text(&header, layout.font_size) <= layout.message.width);
        assert!(ctx.measure_text(&details, layout.font_size * 0.85) <= description.width);
        let parent = Rect::new(0.0, 0.0, 400.0, 250.0);
        ctx.push_clip(parent);
        Component::render(&mut alert, &mut ctx);
        assert_eq!(ctx.current_clip(), Some(parent));
        let bounds = Rect::new(20.0, 25.0, 240.0, 56.0);
        for segment in ctx.ordered_render_segments() {
            if segment.shape.is_empty() && segment.image.is_empty() && segment.text.is_empty() {
                continue;
            }
            let clip = segment.clip.expect("Alert绘制必须有真实片段裁剪");
            assert!(
                clip.x >= bounds.x
                    && clip.y >= bounds.y
                    && clip.right() <= bounds.right()
                    && clip.bottom() <= bounds.bottom()
            );
        }
    }
}

#[test]
fn alert_explicit_compact_height_and_narrow_text_never_leave_component() {
    for (width, height) in [(20.0, 16.0), (80.0, 24.0), (180.0, 48.0), (400.0, 64.0)] {
        let alert = Alert::new(
            AlertConfig::new("错误")
                .description("长描述")
                .closable(true),
        )
        .size(width, height);
        let layout = alert.alert_layout();
        assert_eq!(layout.bounds, Rect::new(0.0, 0.0, width, height));
        for bounds in [
            Some(layout.message),
            layout.description,
            layout.icon,
            layout.close,
        ]
        .into_iter()
        .flatten()
        {
            assert!(
                bounds.x >= 0.0
                    && bounds.y >= 0.0
                    && bounds.right() <= width
                    && bounds.bottom() <= height
            );
        }
        if height == 24.0 {
            assert!(layout.description.is_none());
        }
    }
}

#[test]
fn alert_configuration_and_instance_keep_original_serialized_fields() {
    let alert = Alert::new(
        AlertConfig::new("加载失败")
            .description("原因")
            .banner(true)
            .closable(true)
            .style(AlertStyle::new().width(260.0).height(56.0)),
    );
    let value = serde_json::to_value(&alert).unwrap();
    for key in ["layout_props", "size", "config", "closed", "hovered"] {
        assert!(value.get(key).is_some());
    }
    assert!(value.get("transform").is_none());
    let restored: Alert = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(restored).unwrap(), value);
}
