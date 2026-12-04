//! 使用真实字体位图和最终裁剪顶点验证长中文文本各自的列边界。
use super::*;

#[test]
fn long_query_labels_and_metadata_render_only_inside_their_own_regions() {
    let query = "专业中文关卡命令和资源".repeat(30);
    let label = format!("{query}完整命令原文");
    let shortcut = "Ctrl+Shift+很长的快捷键声明".repeat(12);
    let group = "场景 › 光照环境 › 曝光配置与材质参数".repeat(15);
    let mut palette = CommandPalette::new(vec![
        CommandPaletteItem::new("test.shortcut", &label)
            .shortcut(&shortcut)
            .icon(SemanticIcon::Search),
        CommandPaletteItem::new("test.group", &label).group(&group),
    ]);
    palette.config.width = 320.0;
    palette.set_query(&query);
    palette.open();
    let mut ctx = UIRenderContext::new_headless(400, 300, crate::Theme::light());
    let fonts = ctx.text_renderer.font_system.as_ref().unwrap().clone();
    // 注入实际Swash位图尺寸，让headless产生真实文本顶点，不能只验估算字符串宽度。
    let sources: [&str; 6] = [
        &query,
        &label,
        &shortcut,
        &group,
        "…",
        "↑↓ 选择    Enter 执行    Esc 关闭",
    ];
    for source in sources {
        for size in [11.0, 12.0, 13.0, 14.0] {
            for glyph in &fonts.shape_text(source, size).glyphs {
                if let Some(raster) = fonts.rasterize(glyph) {
                    ctx.text_renderer.glyph_cache.insert(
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
        }
    }
    let panel = palette.panel_rect();
    let mut regions = vec![
        Rect::new(38.0, 0.0, panel.width - 50.0, SEARCH_HEIGHT),
        Rect::new(
            12.0,
            panel.height - FOOTER_HEIGHT,
            panel.width - 24.0,
            FOOTER_HEIGHT,
        ),
    ];
    for (index, item) in palette.items.iter().enumerate() {
        let row = Rect::new(
            6.0,
            SEARCH_HEIGHT + index as f32 * palette.config.row_height,
            panel.width - 12.0,
            palette.config.row_height,
        );
        let (label, metadata) = rendering::row_text_regions(&ctx, row, item);
        assert!(label.right() < metadata.x);
        regions.extend([label, metadata]);
    }
    Component::render(&mut palette, &mut ctx);
    assert!(!ctx.text_renderer.data.vertices.is_empty());
    assert!(ctx.current_clip().is_none(), "文本裁剪栈必须完全退出");
    for quad in ctx.text_renderer.data.vertices.as_chunks::<4>().0 {
        let min_x = quad
            .iter()
            .map(|vertex| vertex.position[0])
            .fold(f32::INFINITY, f32::min);
        let max_x = quad
            .iter()
            .map(|vertex| vertex.position[0])
            .fold(f32::NEG_INFINITY, f32::max);
        let min_y = quad
            .iter()
            .map(|vertex| vertex.position[1])
            .fold(f32::INFINITY, f32::min);
        let max_y = quad
            .iter()
            .map(|vertex| vertex.position[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            regions.iter().any(|rect| min_x >= rect.x - 0.01
                && max_x <= rect.right() + 0.01
                && min_y >= rect.y - 0.01
                && max_y <= rect.bottom() + 0.01),
            "字形越过自己的文字列：({min_x},{min_y})-({max_x},{max_y})"
        );
    }
    assert_eq!(palette.query(), query);
    assert_eq!(palette.items[0].label, label);
    assert_eq!(
        palette.items[0].shortcut.as_deref(),
        Some(shortcut.as_str())
    );
    assert_eq!(palette.items[1].group, group);
}
