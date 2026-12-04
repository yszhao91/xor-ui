//! 独立保原全扫描谓词；只测真实build的借用输出，不复制绘制器。
use super::*;

fn source(count: usize, collapsed: bool) -> EditorToolPanelModel {
    let mut model = EditorToolPanelModel::new("rows-window", "SCM");
    for id in ["staged", "changes"] {
        let mut section = EditorToolSection::new(id, id);
        section.collapsed = collapsed && id == "staged";
        let mut table = EditorToolTable::new(id);
        table.rows = (0..count)
            .map(|index| EditorToolTableRow::new(format!("{id}/{index:05}.rs")))
            .collect();
        section.items.push(EditorToolPanelItem::Table(table));
        model.sections.push(section);
    }
    model
}

fn oracle(layout: &ToolPanelLayout) -> Vec<(&str, usize, [u32; 4])> {
    layout
        .table_rows
        .iter()
        .filter(|(_, _, rect)| {
            !(rect.bottom() <= layout.content_clip.y || rect.y >= layout.content_clip.bottom())
        })
        .map(|(id, index, rect)| {
            (
                id.as_str(),
                *index,
                [
                    rect.x.to_bits(),
                    rect.y.to_bits(),
                    rect.width.to_bits(),
                    rect.height.to_bits(),
                ],
            )
        })
        .collect()
}

fn actual(layout: &ToolPanelLayout) -> Vec<(&str, usize, [u32; 4])> {
    visible_rows(layout)
        .iter()
        .filter(|(_, _, rect)| {
            !(rect.bottom() <= layout.content_clip.y || rect.y >= layout.content_clip.bottom())
        })
        .map(|(id, index, rect)| {
            (
                id.as_str(),
                *index,
                [
                    rect.x.to_bits(),
                    rect.y.to_bits(),
                    rect.width.to_bits(),
                    rect.height.to_bits(),
                ],
            )
        })
        .collect()
}

#[test]
fn scm_visible_row_slice_matches_old_scan_at_edges_and_collapsed_sections() {
    for count in [0, 1, 16, 256, 10_000] {
        for collapsed in [false, true] {
            for height in [0.0_f32, 1.0, 140.0, 164.0, 189.0, 600.0] {
                for scroll in [0.0_f32, 1.0, 27.0, 28.0, 51.0, 52.0, 10_000.0, 500_000.0] {
                    let layout = build(
                        Rect::new(7.0, 11.0, 240.0, height),
                        &source(count, collapsed),
                        scroll,
                    );
                    assert_eq!(
                        actual(&layout),
                        oracle(&layout),
                        "{count}/{collapsed}/{height}/{scroll}"
                    );
                }
            }
        }
    }
}

#[test]
fn scm_visible_row_slice_preserves_large_f32_and_nonfinite_fallback() {
    let model = source(16, false);
    for y in [
        16_777_216.0_f32,
        536_870_912.0,
        f32::MAX,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
        for scroll in [0.0_f32, 24.0, f32::MAX, f32::NAN, f32::INFINITY] {
            let layout = build(Rect::new(0.0, y, 320.0, 600.0), &model, scroll);
            assert_eq!(
                actual(&layout),
                oracle(&layout),
                "y={y:?}/scroll={scroll:?}"
            );
            if !layout.content_clip.y.is_finite()
                || !layout.content_clip.bottom().is_finite()
                || layout
                    .table_rows
                    .first()
                    .is_some_and(|(_, _, rect)| !rect.y.is_finite() || !rect.bottom().is_finite())
            {
                assert_eq!(visible_rows(&layout).len(), layout.table_rows.len());
            }
        }
    }
}

#[test]
fn scm_visible_row_slice_returns_original_borrow_in_original_order() {
    let layout = build(
        Rect::new(0.0, 0.0, 320.0, 600.0),
        &source(10_000, false),
        20_000.0,
    );
    let rows = visible_rows(&layout);
    assert!(!rows.is_empty() && rows.len() < 30);
    assert_eq!(actual(&layout), oracle(&layout));
    let first = layout
        .table_rows
        .iter()
        .position(|row| std::ptr::eq(row, &rows[0]))
        .unwrap();
    assert!(first > 0);
    assert!(std::ptr::eq(
        &layout.table_rows[first..first + rows.len()][0],
        &rows[0]
    ));
}
