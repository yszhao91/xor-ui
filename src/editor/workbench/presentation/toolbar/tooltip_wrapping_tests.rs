//! 原Runtime hover到两个真实Toolbar消费者；完整字形与边界是观察，不复制换行算法。
use super::*;
use crate::core::RenderLayer;
use crate::core::renderer::GlyphInfo;
use crate::{
    CommandPaletteItem, Theme, ToolbarAppearance, ToolbarConfig, ToolbarGroupStyle, UiRuntime,
};

const REASON: &str = "创建群组 · 待实现：尚未接入选中几何的局部上下文与嵌套编辑事务，需完整保留作用域、原点与共享定义的编辑规则，不能把按钮点击冒充建模成功";

fn seed_glyph(
    ctx: &mut UIRenderContext,
    fonts: &crate::core::font::FontSystem,
    glyph: &crate::core::font::ShapedGlyph,
) -> bool {
    let Some(raster) = fonts.rasterize(glyph) else {
        return false;
    };
    if raster.width == 0 || raster.height == 0 {
        return false;
    }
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
    true
}

fn seed_title(ctx: &mut UIRenderContext, title: &str) -> usize {
    let fonts = ctx
        .text_renderer
        .font_system
        .clone()
        .expect("原字体必须可用");
    let shaped = fonts.shape_text_at_scale(title, 13.0, ctx.scale_factor);
    let count = shaped
        .glyphs
        .iter()
        .filter(|glyph| seed_glyph(ctx, &fonts, glyph))
        .count();
    assert!(count > 0, "空图集不能通过完整正文验证");
    count
}

fn render_with_collected_glyphs(runtime: &mut UiRuntime, ctx: &mut UIRenderContext) {
    // 原Runtime先走真实Tooltip/Font收集，行起点会改变Latin subpixel栅格键。
    // headless没有Queue，故按同Owner已收集的shape补图集，而非只预填整段文本。
    runtime.render(ctx);
    let fonts = ctx.text_renderer.font_system.clone().unwrap();
    for shaped in fonts.collected_shapes_for_test(13.0, ctx.scale_factor) {
        for glyph in &shaped.glyphs {
            if !ctx.text_renderer.glyph_cache.contains_key(&glyph.cache_key) {
                seed_glyph(ctx, &fonts, glyph);
            }
        }
    }
    ctx.clear();
    runtime.render(ctx);
}

fn assert_hint(ctx: &UIRenderContext, expected: usize, multiline: bool) {
    let mut color = ctx.theme.colors.bg_popover;
    color[3] = 1.0;
    let mut glyphs = 0;
    for segment in ctx.ordered_render_segments() {
        if segment.z_index < RenderLayer::TOOLTIP.z_index() {
            continue;
        }
        let indices =
            &ctx.text_renderer.data.indices[segment.text.start as usize..segment.text.end as usize];
        assert!(indices.len().is_multiple_of(6));
        glyphs += indices.len() / 6;
    }
    let mut points = ctx
        .ordered_render_segments()
        .into_iter()
        .filter(|segment| segment.z_index >= RenderLayer::TOOLTIP.z_index())
        .flat_map(|segment| {
            ctx.text_renderer.data.indices[segment.text.start as usize..segment.text.end as usize]
                .iter()
        })
        .map(|i| ctx.text_renderer.data.vertices[*i as usize].position);
    let first = points.next().expect("正文不能是空输出");
    let ink = points.fold((first[0], first[1], first[0], first[1]), |b, p| {
        (b.0.min(p[0]), b.1.min(p[1]), b.2.max(p[0]), b.3.max(p[1]))
    });
    let line_height = ctx
        .text_renderer
        .font_system
        .as_ref()
        .unwrap()
        .shape_text(" ", 13.0)
        .line_height;
    let bodies: Vec<_> = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        .filter(|s| {
            s.color == color
                && s.rect.width <= 360.01
                && s.rect.height <= line_height * 8.0 + 12.01
                && s.rect.x <= ink.0
                && s.rect.y <= ink.1
                && s.rect.right() >= ink.2
                && s.rect.bottom() >= ink.3
        })
        .map(|s| s.rect)
        .collect();
    assert_eq!(
        bodies.len(),
        1,
        "原Tooltip层实际墨迹必须落在唯一正文，浅色普通白面板不能冒充"
    );
    let body = bodies[0];
    assert!(body.width > 80.0);
    assert!(body.x >= 11.99 && body.y >= 11.99);
    assert!(body.right() <= ctx.width as f32 - 11.99);
    assert!(body.bottom() <= ctx.height as f32 - 11.99);
    if multiline {
        assert!(body.height > 30.0);
    } else {
        assert_eq!(body.height, 30.0);
    }
    assert_eq!(
        glyphs, expected,
        "长中文及末尾快捷键都须实际绘出，不能用ellipsis代替"
    );
}

fn toolbar(runtime: &mut UiRuntime) -> &mut Toolbar {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
fn toolbar_runtime_long_disabled_reason_and_shortcut_wrap_at_dpi_and_window_edges() {
    let title = format!("{REASON} · Ctrl+G");
    for theme in [Theme::light(), Theme::dark()] {
        for scale in [1.0, 1.5, 2.0] {
            for (x, y) in [(12.0, 12.0), (488.0, 12.0), (12.0, 304.0), (488.0, 304.0)] {
                let mut view = Toolbar::with_config(
                    vec![
                        ToolbarItem::group(
                            "organization",
                            "群组与组件",
                            ToolbarGroupStyle::IconsOnly,
                        ),
                        ToolbarItem::button("pending", "创建群组", 28.0)
                            .icon(crate::SemanticIcon::Group)
                            .tooltip(&title)
                            .disabled(true),
                    ],
                    ToolbarConfig {
                        appearance: ToolbarAppearance::Ribbon,
                        height: 84.0,
                        show_tooltips: true,
                        show_surface: false,
                        ..Default::default()
                    },
                )
                .position(x, y)
                .size(120.0, 84.0);
                view.update_transform(&Transform2D::identity());
                let rect = view
                    .transform
                    .local_rect_to_world(view.item_rect("pending").unwrap());
                let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
                let mut runtime = UiRuntime::new(view);
                runtime.dispatch_event(&UiEvent::pointer_move(point));
                assert_eq!(toolbar(&mut runtime).tooltip_key(), Some("pending"));
                let mut ctx =
                    UIRenderContext::new_headless_with_scale_factor(620, 400, scale, theme.clone());
                let expected = seed_title(&mut ctx, &title);
                render_with_collected_glyphs(&mut runtime, &mut ctx);
                assert_hint(&ctx, expected, true);
                for event in [
                    UiEvent::pointer_down(point),
                    UiEvent::pointer_up(point),
                    UiEvent::pointer_click(point),
                ] {
                    assert!(
                        runtime
                            .dispatch_event(&event)
                            .application_actions
                            .is_empty()
                    );
                }
                assert!(toolbar(&mut runtime).take_clicked_key().is_none());
            }
        }
    }
}

#[test]
fn workbench_runtime_ribbon_preserves_complete_reason_and_shortcut() {
    let title = format!("{REASON} · Ctrl+G");
    let key = "ribbon/command/fixture/group";
    for scale in [1.0, 1.5, 2.0] {
        let profile = EditorWorkbenchProfile {
            grouped_toolbar: true,
            tool_shelf_menu_keys: &["file"],
            ..Default::default()
        };
        let mut w = EditorWorkbench::new_with_profile(980.0, 640.0, profile);
        w.set_document_tool_contribution(Some((
            "直接建模".into(),
            vec![
                CommandPaletteItem::new("fixture/group", REASON)
                    .icon(crate::SemanticIcon::Group)
                    .shortcut("Ctrl+G")
                    .disabled(true)
                    .tool_group("organization", "群组与组件", ToolbarGroupStyle::IconsOnly),
            ],
        )));
        w.update_transform(&Transform2D::identity());
        w.layout();
        w.synchronize_toolbar_model();
        let rect = w
            .toolbar_item_rect(key)
            .expect("原文档Ribbon入口必须真实可见");
        let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
        let mut runtime = UiRuntime::new(w);
        let mut ctx =
            UIRenderContext::new_headless_with_scale_factor(980, 640, scale, Theme::dark());
        runtime.render(&mut ctx);
        runtime.dispatch_event(&UiEvent::pointer_move(point));
        let w = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        assert_eq!(w.toolbar.hovered_key(), Some(key));
        assert_eq!(
            w.toolbar
                .items
                .iter()
                .find(|item| item.key == key)
                .unwrap()
                .tooltip_text(),
            title
        );
        // 初始帧只建立原布局；提示完整性以真实Runtime第二帧的原绘制包为证。
        ctx.clear();
        let expected = seed_title(&mut ctx, &title);
        render_with_collected_glyphs(&mut runtime, &mut ctx);
        assert_hint(&ctx, expected, true);
    }
}

#[test]
fn toolbar_short_hint_keeps_original_single_row_height() {
    let title = "保存 · Ctrl+S";
    let mut view = Toolbar::with_config(
        vec![ToolbarItem::button("save", "保存", 76.0).tooltip(title)],
        ToolbarConfig {
            show_tooltips: true,
            show_surface: false,
            ..Default::default()
        },
    )
    .position(24.0, 24.0)
    .size(240.0, 36.0);
    view.update_transform(&Transform2D::identity());
    let rect = view
        .transform
        .local_rect_to_world(view.item_rect("save").unwrap());
    let mut runtime = UiRuntime::new(view);
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        rect.x + 8.0,
        rect.y + 8.0,
    )));
    let mut ctx = UIRenderContext::new_headless(620, 400, Theme::light());
    let expected = seed_title(&mut ctx, title);
    render_with_collected_glyphs(&mut runtime, &mut ctx);
    assert_hint(&ctx, expected, false);
}
