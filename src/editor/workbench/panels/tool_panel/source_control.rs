//! SCM专用密度与命中布局；所有行操作只提交原动作/路径快照，不执行Git。
use super::{ToolPanelHit, ToolPanelLayout};
use crate::core::Rect;
use crate::editor::workbench::host::*;
mod painting;
mod rows;
#[cfg(test)]
mod tests;
mod tooltip;
pub(super) use painting::render;

pub(in crate::editor::workbench) fn build(
    rect: Rect,
    model: &EditorToolPanelModel,
    scroll: f32,
) -> ToolPanelLayout {
    let inner = Rect::new(
        rect.x + 12.,
        rect.y + 4.,
        (rect.width - 24.).max(1.),
        (rect.height - 8.).max(0.),
    );
    let initialize = model
        .actions
        .iter()
        .any(|action| action.id.as_str() == "init" && action.visible);
    let error = model
        .sections
        .iter()
        .filter(|section| section.id.as_str() == "commit")
        .flat_map(|section| &section.items)
        .any(|item| matches!(item, EditorToolPanelItem::ReadOnlyText(_)));
    let header = Rect::new(
        inner.x,
        inner.y,
        inner.width,
        if initialize { 80. } else { 136. } + if error { 30. } else { 0. },
    );
    let clip = Rect::new(
        rect.x,
        header.bottom(),
        (rect.width - 12.).max(0.),
        (rect.bottom() - header.bottom()).max(0.),
    );
    let mut layout = ToolPanelLayout {
        header,
        content_clip: clip,
        section_headers: Vec::new(),
        items: Vec::new(),
        input_rects: Vec::new(),
        table_headers: Vec::new(),
        table_rows: Vec::new(),
        diagnostic_rows: Vec::new(),
        actions: Vec::new(),
        hits: Vec::new(),
        max_scroll: 0.,
    };
    let message = Rect::new(inner.x, inner.y + 29., inner.width, 54.);
    if !initialize {
        layout.input_rects.push(("message".into(), message));
    }
    action(
        &mut layout,
        if initialize { "init" } else { "commit" },
        Rect::new(
            inner.x,
            if initialize {
                inner.y + 32.
            } else {
                message.bottom() + 8.
            },
            inner.width,
            28.,
        ),
    );
    action(
        &mut layout,
        "refresh",
        Rect::new(inner.right() - 24., inner.y, 22., 22.),
    );
    let mut y = clip.y - scroll;
    for section in model
        .sections
        .iter()
        .filter(|section| section.visible && section.id.as_str() != "commit")
    {
        let bounds = Rect::new(clip.x, y, clip.width, 28.);
        layout.section_headers.push((section.id.clone(), bounds));
        layout
            .hits
            .push((ToolPanelHit::Section(section.id.clone()), bounds));
        y += 28.;
        let table = section.items.iter().find_map(|item| {
            if let EditorToolPanelItem::Table(table) = item {
                Some(table)
            } else {
                None
            }
        });
        if let Some(table) = table {
            if !table.rows.is_empty() {
                let id = if table.id.as_str() == "staged" {
                    "unstage"
                } else {
                    "stage"
                };
                let button = Rect::new(bounds.right() - 30., bounds.y + 3., 22., 22.);
                layout.hits.push((
                    ToolPanelHit::TableAction(table.id.clone(), None, id.into()),
                    button,
                ));
            }
            if section.collapsed {
                continue;
            }
            for (row_index, row) in table.rows.iter().enumerate() {
                let bounds = Rect::new(clip.x, y, clip.width, 24.);
                layout
                    .table_rows
                    .push((table.id.clone(), row_index, bounds));
                layout.hits.push((
                    ToolPanelHit::TableRow(table.id.clone(), row.id.clone()),
                    bounds,
                ));
                let id = if table.id.as_str() == "staged" {
                    "unstage"
                } else {
                    "stage"
                };
                layout.hits.push((
                    ToolPanelHit::TableAction(table.id.clone(), Some(row.id.clone()), id.into()),
                    Rect::new(bounds.right() - 30., y + 1., 22., 22.),
                ));
                y += 24.;
            }
            if table.rows.is_empty() {
                y += 26.;
            }
        } else if !section.collapsed {
            for item in &section.items {
                if let EditorToolPanelItem::Field(field) = item {
                    layout.input_rects.push((
                        field.id.clone(),
                        Rect::new(inner.x, y + 3., inner.width, 30.),
                    ));
                    y += 40.;
                }
            }
            if section.id.as_str() == "branches" {
                for (position, id) in ["checkout", "create"].iter().enumerate() {
                    action(
                        &mut layout,
                        id,
                        Rect::new(
                            inner.x + position as f32 * inner.width / 2.,
                            y,
                            inner.width / 2. - 4.,
                            26.,
                        ),
                    );
                }
                y += 34.;
            }
        }
    }
    layout.max_scroll = (y + scroll - clip.bottom()).max(0.);
    layout
}

fn action(layout: &mut ToolPanelLayout, id: &str, rect: Rect) {
    layout.actions.push((id.into(), rect));
    layout.hits.push((ToolPanelHit::Action(id.into()), rect));
}

pub(in crate::editor::workbench) fn row_action(
    model: &EditorToolPanelModel,
    table_id: &EditorToolTableId,
    row: Option<&EditorToolRowId>,
    action: &EditorToolActionId,
) -> Option<EditorToolActionRequest> {
    let mut request = model.action_request(action)?;
    let table = model
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .find_map(|item| {
            if let EditorToolPanelItem::Table(table) = item
                && table.id == *table_id
            {
                Some(table)
            } else {
                None
            }
        })?;
    let rows = table
        .rows
        .iter()
        .filter(|candidate| candidate.enabled && row.is_none_or(|id| candidate.id == *id))
        .map(|row| row.id.clone())
        .collect::<Vec<_>>();
    if rows.is_empty() {
        return None;
    }
    request.table_selections.clear();
    request.table_selections.insert(table_id.clone(), rows);
    Some(request)
}
