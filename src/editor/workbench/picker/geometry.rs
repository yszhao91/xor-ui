//! 选择窗口的几何计算与子控件布局。

use super::*;

impl WorkbenchPicker {
    pub(super) fn initial_dialog_rect(&self) -> Rect {
        let width = DIALOG_WIDTH.min((self.size.0 - 32.0).max(280.0));
        let height = DIALOG_HEIGHT.min((self.size.1 - 32.0).max(320.0));
        Rect::new(
            (self.size.0 - width) * 0.5,
            (self.size.1 - height) * 0.5,
            width,
            height,
        )
    }

    pub(super) fn dialog_rect(&self) -> Rect {
        self.window
            .placed_rect(self.initial_dialog_rect(), self.size)
    }

    pub(super) fn title_bar_rect(&self) -> Rect {
        let dialog = self.dialog_rect();
        Rect::new(dialog.x, dialog.y, dialog.width, 52.0)
    }

    pub(super) fn search_rect(&self) -> Rect {
        let dialog = self.dialog_rect();
        Rect::new(dialog.x + 20.0, dialog.y + 58.0, dialog.width - 40.0, 34.0)
    }

    pub(super) fn configure_search(&mut self) {
        let rect = self.search_rect();
        self.search.transform.set_position(rect.x, rect.y);
        self.search.size = (rect.width, rect.height);
        self.search
            .update_transform(&self.transform.world_transform);
    }

    pub(super) fn list_rect(&self) -> Rect {
        let dialog = self.dialog_rect();
        Rect::new(
            dialog.x + 20.0,
            dialog.y + 104.0,
            dialog.width - 40.0,
            dialog.height - 164.0,
        )
    }

    pub(super) fn action_rects(&self) -> (Rect, Rect) {
        let dialog = self.dialog_rect();
        let confirm = Rect::new(dialog.right() - 112.0, dialog.bottom() - 44.0, 92.0, 30.0);
        let cancel = Rect::new(confirm.x - 102.0, confirm.y, 92.0, 30.0);
        (cancel, confirm)
    }

    pub(super) fn row_rects(&self) -> Vec<(usize, Rect)> {
        let list = self.list_rect();
        self.visible
            .iter()
            .copied()
            .skip(self.scroll_row)
            .take(self.row_capacity())
            .enumerate()
            .map(|(visible_index, item_index)| {
                (
                    item_index,
                    Rect::new(
                        list.x,
                        list.y + visible_index as f32 * ROW_HEIGHT,
                        (list.width
                            - if self.visible.len() > self.row_capacity() {
                                12.0
                            } else {
                                0.0
                            })
                        .max(0.0),
                        ROW_HEIGHT - 2.0,
                    ),
                )
            })
            .collect()
    }
}
