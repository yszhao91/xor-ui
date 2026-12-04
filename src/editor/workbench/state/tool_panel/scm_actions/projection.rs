//! 模型发布时更新原按钮；布局轮只投影原几何，不重建key或按钮列表。
use super::*;
use crate::editor::workbench::panels::tool_panel::{ToolPanelHit, ToolPanelLayout};
use crate::{Rect, SemanticIcon, ToolbarAppearance, ToolbarConfig, ToolbarItem, Transform2D};

pub(super) fn key(
    table: &EditorToolTableId,
    row: Option<&EditorToolRowId>,
    action: &str,
) -> String {
    serde_json::to_string(&(table.as_str(), row.map(|row| row.as_str()), action))
        .expect("原字符串元组可序列化")
}

impl ScmActionControls {
    /// 只由原Session模型发布调用；原revision变化即取消旧意图，不依赖Input重置分支。
    pub fn reconcile_items(&mut self, model: &EditorToolPanelModel) {
        // 同revision的可见性/行/enable也可变化；发布是显式失效边界。
        self.invalidate_projection();
        if self.revision != Some(model.revision) {
            self.each_mut(|toolbar| {
                toolbar.cancel_pending_activation();
            });
            self.revision = Some(model.revision);
        }
        for (id, table) in &mut self.tables {
            let present = model
                .sections
                .iter()
                .flat_map(|section| &section.items)
                .any(|item| matches!(item, EditorToolPanelItem::Table(source) if source.id == *id));
            if !present {
                table.rows.set_items(Vec::new());
                table.group.set_items(Vec::new());
            }
        }
        for source in model
            .sections
            .iter()
            .flat_map(|section| &section.items)
            .filter_map(|item| {
                if let EditorToolPanelItem::Table(table) = item {
                    Some(table)
                } else {
                    None
                }
            })
        {
            // 对应原SCM build的两种表动作，消费仍经原row_action重新验证。
            let action = if source.id.as_str() == "staged" {
                "unstage"
            } else {
                "stage"
            };
            let spec = model.actions.iter().find(|spec| spec.id.as_str() == action);
            let disabled = spec.is_none_or(|spec| !spec.visible || !spec.enabled);
            let item = |row: Option<&EditorToolRowId>, enabled: bool| {
                ToolbarItem::icon_button(
                    key(&source.id, row, action),
                    if action == "unstage" {
                        SemanticIcon::Minus
                    } else {
                        SemanticIcon::Plus
                    },
                    22.,
                )
                .tooltip(spec.map_or("", |spec| spec.label.as_str()))
                .disabled(disabled || !enabled)
            };
            let controls = self.tables.entry(source.id.clone()).or_default();
            controls.rows.set_items(
                source
                    .rows
                    .iter()
                    .map(|row| item(Some(&row.id), row.enabled))
                    .collect(),
            );
            controls.group.set_items(if source.rows.is_empty() {
                Vec::new()
            } else {
                vec![item(None, source.rows.iter().any(|row| row.enabled))]
            });
        }
        self.prune_retired();
    }

    /// 同一原投影幂等接纳；绘制已有layout时借用，否则仅在失效后构造原layout。
    pub fn configure_projection(
        &mut self,
        model: &EditorToolPanelModel,
        bounds: Rect,
        scroll: f32,
        parent: Transform2D,
        existing: Option<&ToolPanelLayout>,
    ) {
        let stamp = ProjectionStamp {
            source: self.source,
            bounds,
            scroll,
            parent,
        };
        if self.projection_stamp == Some(stamp) {
            return;
        }
        let generated;
        let layout = if let Some(layout) = existing {
            layout
        } else {
            generated = crate::editor::workbench::panels::tool_panel::source_control::build(
                bounds, model, scroll,
            );
            &generated
        };
        self.configure(model, layout, parent);
        self.projection_stamp = Some(stamp);
    }

    fn configure(
        &mut self,
        model: &EditorToolPanelModel,
        layout: &ToolPanelLayout,
        parent: Transform2D,
    ) {
        for (id, controls) in &mut self.tables {
            let source = model
                .sections
                .iter()
                .flat_map(|section| &section.items)
                .find_map(|item| match item {
                    EditorToolPanelItem::Table(table) if table.id == *id => Some(table),
                    _ => None,
                });
            let action = if id.as_str() == "staged" {
                "unstage"
            } else {
                "stage"
            };
            let disabled = model
                .actions
                .iter()
                .find(|spec| spec.id.as_str() == action)
                .is_none_or(|spec| !spec.visible || !spec.enabled);
            for (is_group, toolbar) in [(false, &mut controls.rows), (true, &mut controls.group)] {
                let Some((first, gap, count, bottom)) = column(layout, id, is_group) else {
                    toolbar.config.keyboard_navigation = false;
                    toolbar.set_viewport(Some(Rect::new(0., 0., 0., 0.)));
                    for item in &mut toolbar.items {
                        item.disabled = true;
                    }
                    continue;
                };
                if count != toolbar.items.len() {
                    toolbar.config.keyboard_navigation = false;
                    toolbar.set_viewport(Some(Rect::new(0., 0., 0., 0.)));
                    continue;
                }
                // 只重算原按钮的可视资格，不生成key/label、不替换列表。隐藏项不能键盘激活。
                let hits = layout.hits.iter().filter_map(|(hit, rect)| match hit {
                    ToolPanelHit::TableAction(table, row, _)
                        if table == id && row.is_none() == is_group =>
                    {
                        Some(rect)
                    }
                    _ => None,
                });
                for (index, (item, rect)) in toolbar.items.iter_mut().zip(hits).enumerate() {
                    let enabled = source.is_some_and(|table| {
                        if is_group {
                            table.rows.iter().any(|row| row.enabled)
                        } else {
                            table.rows.get(index).is_some_and(|row| row.enabled)
                        }
                    });
                    let visible = rect.intersection(layout.content_clip);
                    item.disabled =
                        disabled || !enabled || visible.width <= 0. || visible.height <= 0.;
                }
                toolbar.config = ToolbarConfig {
                    height: bottom - first.y,
                    button_height: first.height,
                    padding_x: 0.,
                    gap,
                    show_surface: false,
                    appearance: ToolbarAppearance::Vertical,
                    icon_size: 16.,
                    keyboard_navigation: toolbar.items.iter().any(|item| !item.disabled),
                    show_tooltips: false,
                };
                toolbar.size = (first.width, bottom - first.y);
                toolbar.transform_mut().set_position(first.x, first.y);
                toolbar.update_transform(&parent);
                toolbar.set_viewport(Some(Rect::new(
                    layout.content_clip.x - first.x,
                    layout.content_clip.y - first.y,
                    layout.content_clip.width,
                    layout.content_clip.height,
                )));
            }
        }
    }
}

/// 只读原hit列并验证等距合同，不保存第二份矩形表。
fn column(
    layout: &ToolPanelLayout,
    id: &EditorToolTableId,
    group: bool,
) -> Option<(Rect, f32, usize, f32)> {
    let mut hits = layout.hits.iter().filter_map(|(hit, rect)| match hit {
        ToolPanelHit::TableAction(table, row, _) if table == id && row.is_none() == group => {
            Some(*rect)
        }
        _ => None,
    });
    let first = hits.next()?;
    let second = hits.next();
    let gap = second.map_or(0., |rect| rect.y - first.bottom());
    if gap < 0. {
        return None;
    }
    let mut count = 1;
    let mut bottom = first.bottom();
    for rect in second.into_iter().chain(hits) {
        if rect.x != first.x
            || rect.width != first.width
            || rect.height != first.height
            || (rect.y - (first.y + count as f32 * (first.height + gap))).abs() >= 0.01
        {
            return None;
        }
        count += 1;
        bottom = rect.bottom();
    }
    Some((first, gap, count, bottom))
}
