//! 原UiRuntime、Overlay与混合行高的真实选择合同。
use super::*;
use crate::core::{Theme, UiRuntime, WheelEvent, WheelType};

fn root(runtime: &mut UiRuntime) -> &mut Select {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Select>()
        .unwrap()
}

#[test]
fn mixed_description_rows_scroll_hit_secondary_line_and_keep_selected_title() {
    let options = (0..18)
        .map(|index| {
            let option = SelectOption::new(index.to_string(), format!("标题{index}"));
            if index % 2 == 0 {
                option
            } else if index == 1 {
                option.description("DETAIL")
            } else {
                option.description(format!("{index}条消息"))
            }
        })
        .collect();
    let mut select = Select::new(SelectConfig::new().options(options)).position(20.0, 20.0);
    // 原容器/宿主负责同步父变换；UiRuntime的render不另造一套世界布局。
    select.update_transform(&Transform2D::identity());
    assert_eq!(select.transform.local_to_world(0.0, 0.0), (20.0, 20.0));
    let mut runtime = UiRuntime::new(select);
    let mut render = UIRenderContext::new_headless(360, 340, Theme::light());
    runtime.render(&mut render);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_click(Point::new(30.0, 30.0)))
            .consumed
    );
    assert_eq!(runtime.overlays().len(), 1);
    let rows = root(&mut runtime).visible_option_rects();
    assert_eq!(rows[0].1.height, 32.0);
    assert_eq!(rows[1].1.height, 48.0);
    assert_eq!(rows[1].1.y, rows[0].1.bottom());
    // 仅注入真实12px说明字形：主标题或说明未画时不能靠背景矩形误过验收。
    let mut preview = UIRenderContext::new_headless(360, 340, Theme::light());
    let fonts = preview.text_renderer.font_system.as_ref().unwrap().clone();
    for glyph in &fonts.shape_text("DETAIL", 12.0).glyphs {
        if let Some(raster) = fonts.rasterize(glyph) {
            preview.text_renderer.glyph_cache.insert(
                glyph.cache_key,
                crate::core::renderer::GlyphInfo {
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
    runtime.render(&mut preview);
    let description_bounds = root(&mut runtime).transform.local_rect_to_world(Rect::new(
        rows[1].1.x + 12.0,
        rows[1].1.y + 26.0,
        rows[1].1.width - 48.0,
        22.0,
    ));
    assert!(!preview.text_renderer.data.vertices.is_empty());
    for vertex in &preview.text_renderer.data.vertices {
        assert!(
            (description_bounds.x..=description_bounds.right()).contains(&vertex.position[0]),
            "字形{:?}必须处于说明列{:?}",
            vertex.position,
            description_bounds
        );
        assert!(
            (description_bounds.y..=description_bounds.bottom()).contains(&vertex.position[1]),
            "字形{:?}必须处于说明行{:?}",
            vertex.position,
            description_bounds
        );
    }
    let (x, y) = root(&mut runtime)
        .transform
        .local_to_world(rows[1].1.x + 16.0, rows[1].1.y + 38.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_click(Point::new(x, y)))
            .consumed
    );
    assert_eq!(root(&mut runtime).selected_value(), Some("1"));
    assert_eq!(root(&mut runtime).display_text(), "标题1");
    assert!(runtime.overlays().is_empty());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(30.0, 30.0)));
    let popup_local = root(&mut runtime).dropdown_bounds();
    let popup = root(&mut runtime)
        .transform
        .local_rect_to_world(popup_local);
    assert!(
        runtime
            .dispatch_event(&UiEvent::Wheel(WheelEvent {
                modifiers: Default::default(),
                delta_x: 0.0,
                delta_y: -1000.0,
                wheel_type: WheelType::Line,
                position: Point::new(popup.x + 10.0, popup.y + 10.0)
            }))
            .consumed
    );
    let rows = root(&mut runtime).visible_option_rects();
    let (index, row) = *rows.last().unwrap();
    assert_eq!(index, 17);
    assert!(row.bottom() <= root(&mut runtime).dropdown_bounds().bottom());
    let (x, y) = root(&mut runtime)
        .transform
        .local_to_world(row.x + 16.0, row.y + 38.0);
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(x, y)))
            .consumed
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_click(Point::new(x, y)))
            .consumed
    );
    assert_eq!(root(&mut runtime).selected_value(), Some("17"));
    assert_eq!(root(&mut runtime).display_text(), "标题17");
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(30.0, 30.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    assert_eq!(root(&mut runtime).hovered_index, Some(0));
    assert_eq!(
        root(&mut runtime).visible_option_indices().first(),
        Some(&0)
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    assert_eq!(root(&mut runtime).hovered_index, Some(17));
    assert_eq!(
        root(&mut runtime).visible_option_indices().last(),
        Some(&17)
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert_eq!(root(&mut runtime).selected_value(), Some("17"));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn option_description_is_optional_in_saved_configuration() {
    let option: SelectOption =
        serde_json::from_value(serde_json::json!({"value":"old","label":"标题","disabled":false}))
            .unwrap();
    assert!(option.description.is_none());
    let option = option.description("3条消息");
    let restored: SelectOption =
        serde_json::from_value(serde_json::to_value(&option).unwrap()).unwrap();
    assert_eq!(restored.description.as_deref(), Some("3条消息"));
    assert_eq!(restored.label, "标题");
}
