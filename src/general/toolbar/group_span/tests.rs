//! 标题以原真实字体为oracle；Runtime点击/实际字形与逻辑尺寸分别验证。
use super::*;
use crate::core::renderer::GlyphInfo;
use crate::{Theme, Transform2D, UiRuntime};

fn items() -> Vec<ToolbarItem> {
    vec![
        ToolbarItem::group("common", "常用工具", ToolbarGroupStyle::IconsOnly),
        ToolbarItem::button("move", "移动", 68.0).icon(SemanticIcon::Move3D),
        ToolbarItem::separator(),
        ToolbarItem::group("selection", "选择与筛选", ToolbarGroupStyle::IconsOnly),
        ToolbarItem::button("search", "查找", 68.0).icon(SemanticIcon::Search),
        ToolbarItem::button("more", "", 68.0)
            .icon(SemanticIcon::ChevronDown)
            .tooltip("更多")
            .placement(ToolbarItemPlacement::End),
    ]
}
fn config(appearance: ToolbarAppearance) -> ToolbarConfig {
    ToolbarConfig {
        appearance,
        height: 84.0,
        padding_x: 8.0,
        gap: 4.0,
        show_surface: false,
        ..Default::default()
    }
}
fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn seed_captions(ctx: &mut UIRenderContext) -> usize {
    let fonts = ctx.text_renderer.font_system.clone().unwrap();
    let mut count = 0;
    for title in ["常用工具", "选择与筛选"] {
        let shaped = fonts.shape_text_at_scale(title, 10.0, ctx.scale_factor);
        for glyph in &shaped.glyphs {
            let Some(raster) = fonts.rasterize(glyph) else {
                continue;
            };
            if raster.width == 0 || raster.height == 0 {
                continue;
            }
            count += 1;
            ctx.text_renderer.glyph_cache.insert(
                glyph.cache_key,
                GlyphInfo {
                    uv: [0.75, 0.0, 0.125, 0.25],
                    offset_x: raster.offset_x as f32,
                    offset_y: raster.offset_y as f32,
                    width: raster.width as f32,
                    height: raster.height as f32,
                    is_color: raster.is_color,
                },
            );
        }
    }
    assert!(count > 0);
    count
}

#[test]
fn caption_uses_actual_font_span_and_keeps_28px_members_and_end_anchor() {
    let fonts = crate::core::FontSystem::shared().unwrap();
    for appearance in [ToolbarAppearance::Grouped, ToolbarAppearance::Ribbon] {
        let config = config(appearance);
        let mut values = items();
        if appearance == ToolbarAppearance::Ribbon {
            values.insert(
                0,
                ToolbarItem::toggle("mode", "对象", 84.0)
                    .placement(ToolbarItemPlacement::ContextStart),
            );
            values.push(
                ToolbarItem::button("finish", "完成", 80.0)
                    .placement(ToolbarItemPlacement::ContextEnd),
            );
        }
        let minimum = Toolbar::measure_width(&values, &config).unwrap();
        let t = Toolbar::with_config(values, config).size(minimum, 84.0);
        let common = t.item_rect("toolbar/group/common").unwrap();
        let selection = t.item_rect("toolbar/group/selection").unwrap();
        for (key, text) in [
            ("toolbar/group/common", "常用工具"),
            ("toolbar/group/selection", "选择与筛选"),
        ] {
            let header = t.item_rect(key).unwrap();
            assert!(header.width >= fonts.shape_text(text, 10.0).width + 7.99);
        }
        let first = t.item_rect("move").unwrap();
        let last = t.item_rect("search").unwrap();
        if appearance == ToolbarAppearance::Ribbon {
            assert!(t.item_rect("mode").unwrap().bottom() < first.y);
            assert!(t.item_rect("finish").unwrap().right() <= minimum - 7.99);
        }
        assert_eq!((first.width, first.height), (28.0, 28.0));
        assert_eq!((last.width, last.height), (28.0, 28.0));
        assert!((common.x + common.width * 0.5 - first.x - 14.0).abs() < 0.01);
        assert!(common.right() <= selection.x);
        assert!(selection.right() <= t.item_rect("more").unwrap().x);
        assert!((t.item_rect("more").unwrap().right() - minimum + 8.0).abs() < 0.01);
    }
}

#[test]
fn invalid_group_measurement_has_no_guessed_extent_or_pointer_geometry() {
    let mut config = config(ToolbarAppearance::Ribbon);
    config.gap = f32::NAN;
    assert_eq!(Toolbar::measure_width(&items(), &config), None);
    let t = Toolbar::with_config(items(), config);
    assert_eq!(t.size.0, 1.0);
    assert!(t.item_rects().iter().all(|(_, rect)| rect.width == 0.0));
}

#[test]
fn caption_runtime_draws_complete_titles_at_dpi_without_expanding_buttons_or_spare_hits() {
    for appearance in [ToolbarAppearance::Grouped, ToolbarAppearance::Ribbon] {
        for theme in [Theme::light(), Theme::dark()] {
            for scale in [1.0, 1.5, 2.0] {
                let mut t = Toolbar::with_config(items(), config(appearance))
                    .position(24.0, 24.0)
                    .size(620.0, 84.0);
                t.update_transform(&Transform2D::identity());
                let button = t
                    .transform
                    .local_rect_to_world(t.item_rect("move").unwrap());
                let header = t
                    .transform
                    .local_rect_to_world(t.item_rect("toolbar/group/common").unwrap());
                let spare = Point::new(header.x + 1.0, button.y + 14.0);
                let point = Point::new(button.x + 14.0, button.y + 14.0);
                let mut rt = UiRuntime::new(t);
                for event in [
                    UiEvent::pointer_down(spare),
                    UiEvent::pointer_up(spare),
                    UiEvent::pointer_click(spare),
                ] {
                    rt.dispatch_event(&event);
                }
                assert!(
                    toolbar(&mut rt).take_clicked_key().is_none(),
                    "标题扩展留白不能冒充按钮"
                );
                let mut keys = Vec::new();
                for event in [
                    UiEvent::pointer_down(point),
                    UiEvent::pointer_up(point),
                    UiEvent::pointer_click(point),
                ] {
                    rt.dispatch_event(&event);
                    if let Some(key) = toolbar(&mut rt).take_clicked_key() {
                        keys.push(key);
                    }
                }
                assert_eq!(keys, ["move"]);
                let mut ctx =
                    UIRenderContext::new_headless_with_scale_factor(720, 400, scale, theme.clone());
                let expected = seed_captions(&mut ctx);
                rt.render(&mut ctx);
                assert_eq!(
                    ctx.text_renderer.data.indices.len() / 6,
                    expected,
                    "只有原caption字体装入图集；标题必须全部实际绘出，不是常…/选…"
                );
                assert_eq!(toolbar(&mut rt).item_rect("move").unwrap().width, 28.0);
            }
        }
    }
}
