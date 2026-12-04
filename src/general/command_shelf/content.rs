//! 搜索/分类的正文投影：一个原Toolbar容纳全部组，不拥有第二个命令目录。
use super::*;
use crate::{Toolbar, ToolbarAppearance, ToolbarConfig, ToolbarGroupStyle, ToolbarItem};

#[derive(Debug, Clone, PartialEq)]
struct ContentStamp {
    source: u64,
    styles: u64,
    active: u64,
    collapsed: u64,
    width: u32,
    query: String,
    category: Option<String>,
}
#[derive(Debug, Clone)]
pub(super) struct ShelfGroup {
    pub id: String,
    pub count: usize,
    pub header: usize,
}
#[derive(Debug, Clone)]
pub(super) struct ContentProjection {
    pub toolbar: Toolbar,
    pub sources: Vec<Option<usize>>,
    pub groups: Vec<ShelfGroup>,
    stamp: Option<ContentStamp>,
}
impl Default for ContentProjection {
    fn default() -> Self {
        Self {
            toolbar: Toolbar::with_config(
                Vec::new(),
                ToolbarConfig {
                    appearance: ToolbarAppearance::GroupFlow,
                    padding_x: 4.0,
                    gap: 4.0,
                    icon_size: 16.0,
                    keyboard_navigation: true,
                    show_tooltips: true,
                    show_surface: false,
                    ..Default::default()
                },
            ),
            sources: Vec::new(),
            groups: Vec::new(),
            stamp: None,
        }
    }
}
impl CommandShelf {
    pub(super) fn refresh_content(&self) {
        let width = (self.body_viewport().width - 18.0).max(0.0);
        {
            let cached = self.content.borrow();
            if cached.stamp.as_ref().is_some_and(|stamp| {
                stamp.source == self.source_revision
                    && stamp.styles == self.style_revision
                    && stamp.active == self.active_revision
                    && stamp.collapsed == self.collapsed_revision
                    && stamp.width == width.to_bits()
                    && stamp.query == self.search.value()
                    && stamp.category == self.category
            }) {
                return;
            }
        }
        let mut groups: Vec<(String, String, Vec<usize>)> = Vec::new();
        let mut positions = std::collections::HashMap::new();
        for index in self.matching_indices() {
            let item = &self.items[index];
            let id = item.group_key();
            let position = *positions.entry(id.clone()).or_insert_with(|| {
                groups.push((id, item.group.clone(), Vec::new()));
                groups.len() - 1
            });
            groups[position].2.push(index);
        }
        let styles = self
            .tool_groups()
            .into_iter()
            .map(|group| (group.id, group.style))
            .collect::<std::collections::HashMap<_, _>>();
        let mut values = Vec::new();
        let mut sources = Vec::new();
        let mut headers = Vec::new();
        for (id, label, indices) in groups {
            let count = indices.len();
            let collapsed = self.collapsed.contains(&id) && self.search.value().trim().is_empty();
            let style = styles
                .get(&id)
                .copied()
                .unwrap_or(ToolbarGroupStyle::IconAndText);
            headers.push(ShelfGroup {
                id: id.clone(),
                count,
                header: values.len(),
            });
            values.push(
                ToolbarItem::group(&id, format!("{label}  {count}"), style)
                    .active(!collapsed)
                    .disabled(false),
            );
            sources.push(None);
            if collapsed {
                continue;
            }
            for index in indices {
                let item = &self.items[index];
                let tip = item.shortcut.as_ref().map_or_else(
                    || item.tooltip_text().to_owned(),
                    |shortcut| format!("{} · {shortcut}", item.tooltip_text()),
                );
                let mut button = ToolbarItem::button(&item.action_id, &item.label, 120.0)
                    .tooltip(tip)
                    .disabled(item.disabled)
                    .active(self.active_commands.contains(&item.action_id));
                if let Some(icon) = item.icon {
                    button = button.icon(icon);
                }
                values.push(button);
                sources.push(Some(index));
            }
        }
        let mut cached = self.content.borrow_mut();
        cached.toolbar.set_items(values);
        cached.toolbar.size.0 = width;
        cached.toolbar.size.1 = cached.toolbar.content_height();
        cached.sources = sources;
        cached.groups = headers;
        cached.stamp = Some(ContentStamp {
            source: self.source_revision,
            styles: self.style_revision,
            active: self.active_revision,
            collapsed: self.collapsed_revision,
            width: width.to_bits(),
            query: self.search.value().into(),
            category: self.category.clone(),
        });
    }
    pub(super) fn configure_content(&self, layout: &geometry::ShelfLayout) {
        let mut content = self.content.borrow_mut();
        content
            .toolbar
            .transform
            .set_position(layout.viewport.x, layout.viewport.y - self.offset);
        content
            .toolbar
            .update_transform(&self.transform.world_transform);
        let width = content.toolbar.size.0;
        content.toolbar.set_viewport(Some(Rect::new(
            0.0,
            self.offset,
            width,
            layout.viewport.height,
        )));
    }
    pub(super) fn consume_content_action(&mut self, ctx: &mut EventCtx) {
        let action = self.content.get_mut().toolbar.take_clicked_key();
        if let Some(action) = action {
            let group = {
                let content = self.content.borrow();
                content
                    .groups
                    .iter()
                    .find(|group| content.toolbar.items[group.header].key == action)
                    .map(|group| group.id.clone())
            };
            if let Some(group) = group {
                self.activate_header(geometry::Hit::Group(group), ctx);
            } else {
                self.invoked = Some(action);
            }
        }
    }
    pub(super) fn reveal_content_focus(&mut self, height: f32) {
        let content = self.content.get_mut();
        if let Some(rect) = content
            .toolbar
            .focused_key()
            .and_then(|key| content.toolbar.item_rect(key))
        {
            if rect.y < self.offset {
                self.offset = rect.y;
            } else if rect.bottom() > self.offset + height {
                self.offset = (rect.bottom() - height).max(0.0);
            }
        }
    }
    /// 仅是当前呈现诊断；不把缺失图标替换为无关动作。
    pub fn group_fallbacks(&self) -> Vec<(String, crate::ToolbarGroupFallback)> {
        self.refresh_content();
        self.content.borrow().toolbar.group_fallbacks()
    }
}
