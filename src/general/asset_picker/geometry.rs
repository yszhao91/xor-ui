//! 弹窗、预览网格和滚动条共用几何；绘制与命中不分别计算。
use super::*;
use crate::layout::scrollbar::VerticalScrollMetrics;

pub(super) const TILE_HEIGHT: f32 = 148.0;
pub(super) const GAP: f32 = 12.0;

impl AssetPicker {
    /// 用于宿主/自动化定位原选择窗口，不暴露绘制内部细节。
    pub fn dialog_rect(&self) -> Rect {
        let width = 880.0_f32.min((self.size.0 - 32.0).max(240.0));
        let height = 620.0_f32.min((self.size.1 - 32.0).max(240.0));
        Rect::new(
            (self.size.0 - width) / 2.0,
            (self.size.1 - height) / 2.0,
            width,
            height,
        )
    }
    pub(super) fn grid_rect(&self) -> Rect {
        let dialog = self.dialog_rect();
        let details = if dialog.width >= 680.0 { 228.0 } else { 0.0 };
        let top = if dialog.width < 520.0 { 158.0 } else { 118.0 };
        Rect::new(
            dialog.x + 20.0,
            dialog.y + top,
            (dialog.width - 40.0 - details).max(1.0),
            (dialog.height - top - 72.0).max(1.0),
        )
    }
    pub(super) fn columns(&self) -> usize {
        ((self.grid_rect().width - 12.0 + GAP) / (132.0 + GAP))
            .floor()
            .max(1.0) as usize
    }
    pub(super) fn content_height(&self) -> f32 {
        self.visible.len().div_ceil(self.columns()) as f32 * TILE_HEIGHT
    }
    pub(super) fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.clamp(
            0.0,
            (self.content_height() - self.grid_rect().height).max(0.0),
        );
    }
    pub(super) fn scrollbar(&self) -> Option<VerticalScrollMetrics> {
        let grid = self.grid_rect();
        VerticalScrollMetrics::new(
            Rect::new(grid.right() - 12.0, grid.y, 12.0, grid.height),
            self.content_height(),
            self.scroll,
        )
    }
    pub(super) fn tile_rects(&self) -> Vec<(usize, Rect)> {
        let grid = self.grid_rect();
        let columns = self.columns();
        let width = ((grid.width - 12.0 - GAP * (columns - 1) as f32) / columns as f32).max(1.0);
        let first_row = (self.scroll / TILE_HEIGHT).floor() as usize;
        let count = (grid.height / TILE_HEIGHT).ceil() as usize + 1;
        self.visible
            .iter()
            .copied()
            .enumerate()
            .skip(first_row * columns)
            .take(count * columns)
            .map(|(index, item)| {
                (
                    item,
                    Rect::new(
                        grid.x + (index % columns) as f32 * (width + GAP),
                        grid.y + (index / columns) as f32 * TILE_HEIGHT - self.scroll,
                        width,
                        TILE_HEIGHT - GAP,
                    ),
                )
            })
            .collect()
    }
    pub(super) fn keep_selection_visible(&mut self) {
        let Some(index) = self
            .visible
            .iter()
            .position(|index| self.selected.as_deref() == Some(&self.entries[*index].item.id))
        else {
            return;
        };
        let top = (index / self.columns()) as f32 * TILE_HEIGHT;
        let height = self.grid_rect().height;
        if top < self.scroll {
            self.scroll = top;
        }
        if top + TILE_HEIGHT > self.scroll + height {
            self.scroll = top + TILE_HEIGHT - height;
        }
        self.clamp_scroll();
    }
    pub(super) fn configure_controls(&mut self) {
        let dialog = self.dialog_rect();
        self.search
            .transform
            .set_position(dialog.x + 20.0, dialog.y + 66.0);
        let import_width = 100.0_f32.min((dialog.width - 140.0).max(64.0));
        self.import
            .transform
            .set_position(dialog.right() - 20.0 - import_width, dialog.y + 18.0);
        self.import.size = (import_width, 28.0);
        self.import.explicit_size = true;
        self.import.config.style = Some(
            self.import
                .config
                .style
                .take()
                .unwrap_or_default()
                .size(import_width, 28.0),
        );
        self.import
            .update_transform(&self.transform.world_transform);
        let narrow = dialog.width < 520.0;
        self.search.size = (
            if narrow {
                dialog.width - 40.0
            } else {
                dialog.width - 240.0
            },
            34.0,
        );
        self.folder.transform.set_position(
            if narrow {
                dialog.x + 20.0
            } else {
                dialog.right() - 200.0
            },
            dialog.y + if narrow { 106.0 } else { 66.0 },
        );
        self.folder.size = (if narrow { dialog.width - 40.0 } else { 180.0 }, 34.0);
        let button_width = ((dialog.width - 64.0) / 3.0).min(100.0);
        for (button, x) in [
            (&mut self.clear, dialog.x + 20.0),
            (&mut self.cancel, dialog.right() - 32.0 - button_width * 2.0),
            (&mut self.confirm, dialog.right() - 20.0 - button_width),
        ] {
            button.transform.set_position(x, dialog.bottom() - 48.0);
            button.size = (button_width, 32.0);
            button.explicit_size = true;
            button.config.style = Some(
                button
                    .config
                    .style
                    .take()
                    .unwrap_or_default()
                    .size(button_width, 32.0),
            );
            button.update_transform(&self.transform.world_transform);
        }
        self.search
            .update_transform(&self.transform.world_transform);
        self.folder
            .update_transform(&self.transform.world_transform);
    }
}
