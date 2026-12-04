//! 真实字体簇、跨段代码及软换行复制合同。
use super::*;
use crate::{MarkdownCache, Theme, UIRenderContext};
#[test]
fn shaped_utf8_drag_selection_copies_across_paragraph_and_code_without_markup() {
    let ctx = UIRenderContext::new_headless(500, 500, Theme::light());
    let mut cache = MarkdownCache::default();
    let layout = cache.update(
        &ctx,
        "中文 **粗体** 段落。\n\n第二段。\n\n```rust\nlet x = 2;\nlet y = 3;\n```",
        1,
        450.0,
        true,
    );
    let original = layout.selected_text(MarkdownSelection {
        anchor: 0,
        cursor: usize::MAX,
    });
    assert_eq!(
        original,
        "中文 粗体 段落。\n\n第二段。\n\nlet x = 2;\nlet y = 3;"
    );
    let run = layout
        .chunks
        .iter()
        .flat_map(|chunk| &chunk.runs)
        .find(|run| !run.carets.is_empty())
        .unwrap();
    let origin = Point::new(17.0, 32.0);
    let begin = layout
        .selection_offset(
            Point::new(origin.x + run.bounds.x, origin.y + run.bounds.y + 3.0),
            origin,
        )
        .unwrap();
    let selection = MarkdownSelection {
        anchor: begin,
        cursor: original.len(),
    };
    assert_eq!(layout.selected_text(selection), original);
    assert_eq!(
        layout.selected_text(MarkdownSelection {
            anchor: original.len(),
            cursor: begin
        }),
        original
    );
    assert!(!layout.selection_rects(selection).is_empty());
}
#[test]
fn soft_wrap_is_not_copied_as_line_break_and_endpoints_stay_utf8_safe() {
    let ctx = UIRenderContext::new_headless(120, 500, Theme::light());
    let text = "中文可复制，字体不同宽度 iiiWWW。".repeat(8);
    let mut cache = MarkdownCache::default();
    let layout = cache.update(&ctx, &text, 1, 70.0, true);
    assert_eq!(
        layout.selected_text(MarkdownSelection {
            anchor: 0,
            cursor: usize::MAX
        }),
        text
    );
    for run in layout.chunks.iter().flat_map(|chunk| &chunk.runs) {
        for &(byte, x) in &run.carets {
            assert!(run.text.is_char_boundary(run.range.start + byte));
            let offset = layout
                .selection_offset(
                    Point::new(run.bounds.x + x, run.bounds.y + 2.0),
                    Point::default(),
                )
                .unwrap();
            let copied = layout.selected_text(MarkdownSelection {
                anchor: 0,
                cursor: offset,
            });
            assert!(text.starts_with(&copied));
        }
    }
}
#[test]
fn streaming_append_retains_selected_prefix_and_clipped_highlight() {
    let mut ctx = UIRenderContext::new_headless(300, 140, Theme::light());
    let mut cache = MarkdownCache::default();
    let selection = MarkdownSelection {
        anchor: 0,
        cursor: "初始段落".len(),
    };
    cache.update(&ctx, "初始段落\n\n", 1, 240.0, false);
    let layout = cache.update_append(&ctx, "初始段落\n\n流式增加的内容。", 2, 240.0, false);
    assert_eq!(layout.selected_text(selection), "初始段落");
    let viewport = Rect::new(4.0, 12.0, 180.0, 40.0);
    layout.render_selected(&mut ctx, Point::new(4.0, -8.0), viewport, Some(selection));
    assert_eq!(layout.selected_text(selection), "初始段落");
}
