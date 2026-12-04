//! 只对原行hover或原Toolbar键盘提示的目标绘制；不逐行创建动作key。
use super::*;
use crate::editor::workbench::panels::tool_panel::{ToolPanelHit, ToolPanelLayout};
use crate::{Point, Rect, UIRenderContext};
type Target = (String, Option<String>, String);

fn matches_target(hit: &ToolPanelHit, target: &Target) -> bool {
    matches!(hit, ToolPanelHit::TableAction(table, row, action)
        if table.as_str() == target.0 && row.as_ref().map(|row| row.as_str()) == target.1.as_deref()
            && action.as_str() == target.2)
}

impl ScmActionControls {
    pub fn paint(
        &mut self,
        ctx: &mut UIRenderContext,
        layout: &ToolPanelLayout,
        hovered_row: Option<(&EditorToolTableId, &EditorToolRowId)>,
        point: Option<Point>,
    ) {
        for (id, controls) in &mut self.tables {
            for (is_group, toolbar) in [(false, &mut controls.rows), (true, &mut controls.group)] {
                let focus = toolbar
                    .focus_indicator_key()
                    .and_then(|key| serde_json::from_str::<Target>(key).ok());
                // 没有原hover或真实键盘提示目标的列无需遍历所有命中。
                let hovered_column = if is_group {
                    point.is_some_and(|point| {
                        layout.section_headers.iter().any(|(section, header)| {
                            section.as_str() == id.as_str() && header.contains(point)
                        })
                    })
                } else {
                    hovered_row.is_some_and(|(table, _)| table == id)
                };
                if !hovered_column && focus.is_none() {
                    continue;
                }
                for (hit, bounds) in &layout.hits {
                    let ToolPanelHit::TableAction(table, row, _) = hit else {
                        continue;
                    };
                    if table != id || row.is_none() != is_group {
                        continue;
                    }
                    let hovered = if let Some(row) = row {
                        hovered_row == Some((table, row))
                    } else {
                        hovered_column
                    };
                    if hovered
                        || focus
                            .as_ref()
                            .is_some_and(|target| matches_target(hit, target))
                    {
                        // 原Toolbar整列绘制仅裁出原目标按钮，保原控件的按压/禁用/焦点样式。
                        ctx.push_clip(*bounds);
                        Component::render(toolbar, ctx);
                        ctx.pop_clip();
                    }
                }
            }
        }
    }

    pub fn tooltip_target(&self, layout: &ToolPanelLayout) -> Option<(Rect, String)> {
        for controls in self.tables.values() {
            for toolbar in [&controls.rows, &controls.group] {
                let Some(key) = toolbar.tooltip_key() else {
                    continue;
                };
                let Ok(target) = serde_json::from_str::<Target>(key) else {
                    continue;
                };
                let Some(item) = toolbar.items.iter().find(|item| item.key == key) else {
                    continue;
                };
                let bounds = layout.hits.iter().find_map(|(hit, bounds)| {
                    let visible = bounds.intersection(layout.content_clip);
                    (matches_target(hit, &target) && visible.width > 0. && visible.height > 0.)
                        .then_some(*bounds)
                });
                if let Some(bounds) = bounds {
                    return Some((bounds, item.tooltip_text().to_owned()));
                }
            }
        }
        None
    }
}
