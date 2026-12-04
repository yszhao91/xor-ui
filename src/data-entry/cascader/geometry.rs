//! geometry：复用原类型和状态，保留原执行顺序。
use super::*;

impl Cascader {
    pub(super) fn control_height(&self) -> f32 {
        self.size.1.max(CONTROL_HEIGHT)
    }

    pub(super) fn control_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.control_height())
    }

    pub(super) fn clear_rect(&self) -> Rect {
        Rect::new(
            self.size.0 - PADDING_X - CLEAR_SIZE - 18.0,
            (self.control_height() - CLEAR_SIZE) / 2.0,
            CLEAR_SIZE,
            CLEAR_SIZE,
        )
    }

    pub(super) fn show_clear(&self) -> bool {
        self.config.allow_clear
            && !self.config.disabled
            && !self.selected_path.is_empty()
            && matches!(self.state, CascaderState::Hover | CascaderState::Focus)
    }

    pub(super) fn dropdown_y(&self) -> f32 {
        self.control_height() + DROPDOWN_GAP
    }

    pub(super) fn column_count(&self) -> usize {
        self.column_paths().len().max(1)
    }

    pub(super) fn dropdown_height(&self) -> f32 {
        let rows = self
            .column_paths()
            .iter()
            .filter_map(|path| self.options_at_path(path))
            .map(|options| options.len().clamp(1, MAX_VISIBLE_ROWS))
            .max()
            .unwrap_or(1);
        rows as f32 * OPTION_HEIGHT
    }

    pub(super) fn dropdown_bounds(&self) -> Rect {
        Rect::new(
            0.0,
            self.dropdown_y(),
            self.column_count() as f32 * COLUMN_WIDTH,
            self.dropdown_height(),
        )
    }

    pub(super) fn option_rect(&self, level: usize, row: usize) -> Rect {
        Rect::new(
            level as f32 * COLUMN_WIDTH,
            self.dropdown_y() + row as f32 * OPTION_HEIGHT,
            COLUMN_WIDTH,
            OPTION_HEIGHT,
        )
    }

    pub(super) fn overlay_bounds(&self) -> Rect {
        let control = self.control_bounds();
        let dropdown = self.dropdown_bounds();
        let x = control.x.min(dropdown.x);
        let y = control.y.min(dropdown.y);
        let right = control.right().max(dropdown.right());
        let bottom = control.bottom().max(dropdown.bottom());
        self.transform
            .local_rect_to_world(Rect::new(x, y, right - x, bottom - y))
    }

    pub(super) fn target_at(&self, point: Point) -> Option<CascaderTarget> {
        if self.show_clear() && self.clear_rect().contains(point) {
            return Some(CascaderTarget::Clear);
        }
        if self.control_bounds().contains(point) {
            return Some(CascaderTarget::Control);
        }
        if !self.is_open || !self.dropdown_bounds().contains(point) {
            return None;
        }

        let level = (point.x / COLUMN_WIDTH).floor() as usize;
        let row = ((point.y - self.dropdown_y()) / OPTION_HEIGHT).floor() as usize;
        let column_paths = self.column_paths();
        let parent_path = column_paths.get(level)?;
        let options = self.options_at_path(parent_path)?;
        if row >= options.len().min(MAX_VISIBLE_ROWS) {
            return None;
        }
        Some(CascaderTarget::Option { level, index: row })
    }
}
