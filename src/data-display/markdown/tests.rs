//! 真实字体、UTF-8原文复制与有界大段落流式合同。
use super::model::SurfaceKind;
use super::*;
use crate::core::renderer::GlyphInfo;
use crate::core::{Point, Rect, Theme, UIRenderContext};

#[test]
fn markdown_layout_keeps_original_code_and_semantic_styles() {
    let ctx = UIRenderContext::new_headless(400, 600, Theme::light());
    let source = "# 中文标题\n\n**粗体** 与 `let x`\n\n- 列表\n\n> 引用\n\n```rust\nlet 名称 = \"原文\";\n```\n\n| 列 | 值 |\n| --- | --- |\n| 中文 | 二 |\n\n<script>文字</script>\n";
    let original = source.to_owned();
    let mut cache = MarkdownCache::default();
    let layout = cache.update(&ctx, source, 1, 320.0, true);
    let runs: Vec<_> = layout.chunks.iter().flat_map(|chunk| &chunk.runs).collect();
    assert!(runs.iter().any(|run| run.style.bold && run.size > 14.0));
    assert!(
        runs.iter()
            .any(|run| run.style.monospace && run.inline_code)
    );
    let displayed = runs
        .iter()
        .map(|run| &run.text[run.range.clone()])
        .collect::<String>();
    assert!(displayed.contains("粗体"));
    assert!(!displayed.contains("**"));
    assert!(displayed.contains("<script>文字</script>"));
    assert!(
        layout
            .chunks
            .iter()
            .flat_map(|chunk| &chunk.surfaces)
            .any(|surface| matches!(surface.kind, SurfaceKind::Quote))
    );
    assert!(
        layout
            .chunks
            .iter()
            .flat_map(|chunk| &chunk.surfaces)
            .any(|surface| matches!(surface.kind, SurfaceKind::TableHeader))
    );
    let target = layout
        .chunks
        .iter()
        .flat_map(|chunk| &chunk.copies)
        .next()
        .unwrap();
    let origin = Point::new(10.0, 20.0);
    let hit = layout
        .code_copy_target(
            Point::new(
                origin.x + target.bounds.x + 1.0,
                origin.y + target.bounds.y + 1.0,
            ),
            origin,
        )
        .unwrap();
    assert_eq!(&source[hit.source_range], "let 名称 = \"原文\";\n");
    assert_eq!(source, original);
}

#[test]
fn markdown_renders_real_styled_glyphs_inside_visible_clip() {
    let mut ctx = UIRenderContext::new_headless(220, 160, Theme::light());
    let fonts = ctx.text_renderer.font_system.as_ref().unwrap().clone();
    let mut cache = MarkdownCache::default();
    let source = "# 标题\n\n**真实粗体中文很长很长很长很长** 与 `iiiiWWWW`";
    let layout = cache.update(&ctx, source, 1, 180.0, true);
    for run in layout.chunks.iter().flat_map(|chunk| &chunk.runs) {
        let shaped = fonts.shape_styled_at_scale(
            &run.text[run.range.clone()],
            run.size,
            ctx.scale_factor,
            run.style,
        );
        for glyph in &shaped.glyphs {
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
    }
    let viewport = Rect::new(10.0, 20.0, 180.0, 100.0);
    layout.render(&mut ctx, Point::new(10.0, 20.0), viewport);
    assert!(!ctx.text_renderer.data.vertices.is_empty());
    for vertex in &ctx.text_renderer.data.vertices {
        assert!((viewport.x..=viewport.right()).contains(&vertex.position[0]));
        assert!((viewport.y..=viewport.bottom()).contains(&vertex.position[1]));
    }
    assert!(ctx.current_clip().is_none());
    assert_eq!(ctx.get_current_transform(), (0.0, 0.0));
}

#[test]
fn million_byte_pending_paragraph_append_only_reworks_tail() {
    let ctx = UIRenderContext::new_headless(400, 300, Theme::light());
    let mut cache = MarkdownCache::default();
    let mut source = format!("**{}", "中".repeat(350_000));
    cache.update_append(&ctx, &source, 1, 360.0, false);
    assert!(cache.stats().last_parsed_bytes <= 16 * 1024);
    let first = cache.layout().unwrap().chunks[0].clone();
    for revision in 2..5 {
        source.push_str("追加中文");
        cache.update_append(&ctx, &source, revision, 360.0, false);
        assert_eq!(cache.stats().last_parsed_bytes, 0);
        assert_eq!(cache.stats().last_scanned_bytes, 0);
        assert!(cache.stats().last_shaped_bytes <= 8 * 1024 + 12);
        assert!(std::sync::Arc::ptr_eq(
            &first,
            &cache.layout().unwrap().chunks[0]
        ));
    }
    source.push_str("**");
    cache.update_append(&ctx, &source, 5, 360.0, true);
    assert_eq!(cache.stats().last_parsed_bytes, source.len());
    assert_eq!(cache.stats().last_scanned_bytes, 0);
    assert!(
        cache
            .layout()
            .unwrap()
            .chunks
            .iter()
            .flat_map(|chunk| &chunk.runs)
            .all(|run| run.style.bold)
    );
    let count = cache.stats().reflow_count;
    cache.update_append(&ctx, &source, 5, 360.0, true);
    assert_eq!(cache.stats().reflow_count, count);
}

#[test]
fn replacement_width_and_dpi_invalidate_the_derived_layout() {
    let mut ctx = UIRenderContext::new_headless(400, 300, Theme::light());
    let mut cache = MarkdownCache::default();
    cache.update(&ctx, "原文\n\n尾部", 1, 240.0, false);
    cache.update(&ctx, "替换\n\n尾部", 2, 240.0, false);
    let displayed = cache
        .layout()
        .unwrap()
        .chunks
        .iter()
        .flat_map(|chunk| &chunk.runs)
        .map(|run| &run.text[run.range.clone()])
        .collect::<String>();
    assert!(displayed.starts_with("替换"));
    assert!(cache.stats().last_scanned_bytes > 0);
    let count = cache.stats().reflow_count;
    cache.update(&ctx, "替换\n\n尾部", 2, 160.0, false);
    assert_eq!(cache.stats().reflow_count, count + 1);
    ctx.scale_factor = 1.5;
    cache.update(&ctx, "替换\n\n尾部", 2, 160.0, false);
    assert_eq!(cache.stats().reflow_count, count + 2);
}

#[test]
fn task_markers_survive_tight_and_loose_lists_and_unknown_tildes_stay_literal() {
    for source in ["- [x] 完成\n- [ ] 待办\n", "- [x] 完成\n\n- [ ] 待办\n"] {
        let parsed = super::parser::parse(source, 0);
        assert_eq!(parsed.blocks.len(), 2);
        assert!(parsed.blocks[0].prefix.contains("☑"));
        assert!(!parsed.blocks[0].prefix.contains("☐"));
        assert!(parsed.blocks[1].prefix.contains("☐"));
        assert!(!parsed.blocks[1].prefix.contains("☑"));
    }
    let parsed = super::parser::parse("~~保留未实现语法~~", 0);
    let displayed = parsed
        .blocks
        .iter()
        .flat_map(|block| &block.spans)
        .map(|span| span.text.as_ref())
        .collect::<String>();
    assert_eq!(displayed, "~~保留未实现语法~~");
}

#[test]
fn streamed_partial_table_keeps_all_rows_until_a_real_blank_boundary() {
    let ctx = UIRenderContext::new_headless(500, 600, Theme::light());
    let mut streamed = MarkdownCache::default();
    let mut source = String::new();
    let fragments = [
        "# AI工作台\n\n**用于展示排版与内容结构。**\n\n| 能力 | 说明 |\n|------|------|\n|",
        " 场景查询 | 读取",
        "场景 |\n| 资源检查 | 检查资源 |\n|",
        " 诊断 | 查看诊断 |\n\n* 列表一\n*",
        " 列表二\n\n```rust\nlet s = \"中文\";\n",
        "println!(\"{}\", s);\n```",
    ];
    for (index, fragment) in fragments.iter().enumerate() {
        source.push_str(fragment);
        streamed.update_append(&ctx, &source, index as u64, 440.0, false);
    }
    streamed.update_append(&ctx, &source, fragments.len() as u64, 440.0, true);
    let final_layout = streamed.layout().unwrap();
    let cells = final_layout
        .chunks
        .iter()
        .flat_map(|chunk| &chunk.surfaces)
        .filter(|surface| matches!(surface.kind, SurfaceKind::TableCell))
        .count();
    assert_eq!(
        cells,
        3 * 2,
        "streaming must not freeze a header-only table"
    );
    let mut direct = MarkdownCache::default();
    let direct_layout = direct.update(&ctx, &source, 1, 440.0, true);
    let signature = |layout: &MarkdownLayout| {
        layout
            .chunks
            .iter()
            .flat_map(|chunk| &chunk.runs)
            .map(|run| {
                (
                    run.text[run.range.clone()].to_owned(),
                    run.bounds,
                    run.style,
                )
            })
            .collect::<Vec<_>>()
    };
    let actual = signature(final_layout);
    assert_eq!(actual, signature(direct_layout));
    assert!(!actual.iter().any(|(text, _, _)| text.contains('|')));
    assert_eq!(final_layout.height(), direct_layout.height());
    let copy = final_layout
        .chunks
        .iter()
        .flat_map(|chunk| &chunk.copies)
        .next()
        .unwrap();
    assert_eq!(
        &source[copy.source_range.clone()],
        "let s = \"中文\";\nprintln!(\"{}\", s);\n"
    );
}
