//! 原Toolbar组的单一流式几何，供真实Shelf正文绘制/命中/滚动共用。
use super::groups::{ResolvedToolbarGroup, ToolbarGroupStyle};
use crate::Rect;

pub(super) struct FlowItem {
    pub index: usize,
    pub rect: Rect,
}
pub(super) struct FlowGroup {
    pub header: Option<usize>,
    pub rect: Rect,
}
pub(super) struct FlowLayout {
    pub groups: Vec<FlowGroup>,
    pub items: Vec<FlowItem>,
    pub content_height: f32,
}

/// 全部尺寸为逻辑像素，DPI交给原Runtime转换，不能重复乘缩放。
pub(super) fn layout_groups(groups: &[ResolvedToolbarGroup], width: f32) -> FlowLayout {
    const PADDING: f32 = 4.0;
    const GAP: f32 = 4.0;
    const COMPACT: f32 = 28.0;
    const LABELLED: f32 = 36.0;
    let width = width.max(0.0);
    let padding = PADDING.min(width * 0.5);
    let available = (width - padding * 2.0).max(0.0);
    let mut layout = FlowLayout {
        groups: Vec::new(),
        items: Vec::new(),
        content_height: 0.0,
    };
    let mut y = 0.0;
    for group in groups {
        if group.header.is_some() {
            layout.groups.push(FlowGroup {
                header: group.header,
                rect: Rect::new(padding, y, available, 22.0),
            });
            y += 24.0;
        }
        // 极窄区不留不可见命中；正常Dock最小宽度和原滚动条由宿主持有。
        if available < 24.0 {
            continue;
        }
        let compact = group.style == ToolbarGroupStyle::IconsOnly;
        let columns = if compact {
            ((available + GAP) / (COMPACT + GAP)).floor().max(1.0) as usize
        } else if available >= 244.0 {
            2
        } else {
            1
        };
        let cell_width = if compact {
            COMPACT.min(available)
        } else {
            (available - GAP * columns.saturating_sub(1) as f32) / columns as f32
        };
        let height = if compact { COMPACT } else { LABELLED };
        for (position, index) in group.members.clone().enumerate() {
            layout.items.push(FlowItem {
                index,
                rect: Rect::new(
                    padding + (position % columns) as f32 * (cell_width + GAP),
                    y + (position / columns) as f32 * (height + GAP),
                    cell_width,
                    height,
                ),
            });
        }
        let rows = group.members.len().div_ceil(columns);
        y += rows as f32 * (height + GAP) + if rows > 0 { 6.0 } else { 0.0 };
    }
    layout.content_height = y;
    layout
}

impl super::Toolbar {
    pub(super) fn flow_layout(&self) -> FlowLayout {
        layout_groups(&self.resolved_groups(), self.size.0)
    }
    pub(super) fn flow_rects(&self) -> Vec<(usize, Rect)> {
        let layout = self.flow_layout();
        let mut rects = vec![(0, Rect::new(0.0, 0.0, 0.0, 0.0)); self.items.len()];
        for (index, slot) in rects.iter_mut().enumerate() {
            slot.0 = index;
        }
        for group in layout.groups {
            if let Some(header) = group.header {
                rects[header].1 = group.rect;
            }
        }
        for item in layout.items {
            rects[item.index].1 = item.rect;
        }
        rects
    }
    /// 同一组几何的内容高度，滚动继续由原父容器拥有。
    pub fn content_height(&self) -> f32 {
        if self.config.appearance == super::ToolbarAppearance::GroupFlow {
            self.flow_layout().content_height
        } else {
            self.size.1
        }
    }
}

#[cfg(test)]
mod tests;
