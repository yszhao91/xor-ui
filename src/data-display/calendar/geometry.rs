//! geometry：复用原类型和状态，保留原执行顺序。
use super::*;

impl Calendar {
    pub(super) fn header_rect(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, HEADER_HEIGHT)
    }

    pub(super) fn prev_rect(&self) -> Rect {
        Rect::new(OUTER_PADDING, 10.0, CONTROL_SIZE, CONTROL_SIZE)
    }

    pub(super) fn next_rect(&self) -> Rect {
        Rect::new(
            OUTER_PADDING + CONTROL_SIZE + CONTROL_GAP,
            10.0,
            CONTROL_SIZE,
            CONTROL_SIZE,
        )
    }

    pub(super) fn today_rect(&self) -> Rect {
        Rect::new(self.size.0 - OUTER_PADDING - 70.0, 10.0, 70.0, CONTROL_SIZE)
    }

    pub(super) fn mode_rect(&self) -> Rect {
        Rect::new(self.today_rect().x - 74.0, 10.0, 66.0, CONTROL_SIZE)
    }

    pub(super) fn month_grid_rect(&self) -> Rect {
        Rect::new(
            OUTER_PADDING,
            HEADER_HEIGHT + WEEKDAY_HEIGHT,
            self.size.0 - OUTER_PADDING * 2.0,
            self.size.1 - HEADER_HEIGHT - WEEKDAY_HEIGHT - OUTER_PADDING,
        )
    }

    pub(super) fn weekday_rect(&self) -> Rect {
        Rect::new(
            OUTER_PADDING,
            HEADER_HEIGHT,
            self.size.0 - OUTER_PADDING * 2.0,
            WEEKDAY_HEIGHT,
        )
    }

    pub(super) fn year_grid_rect(&self) -> Rect {
        Rect::new(
            OUTER_PADDING,
            HEADER_HEIGHT + OUTER_PADDING,
            self.size.0 - OUTER_PADDING * 2.0,
            self.size.1 - HEADER_HEIGHT - OUTER_PADDING * 2.0,
        )
    }

    pub(super) fn control_at(&self, point: Point) -> Option<CalendarControl> {
        [
            (CalendarControl::Prev, self.prev_rect()),
            (CalendarControl::Next, self.next_rect()),
            (CalendarControl::Mode, self.mode_rect()),
            (CalendarControl::Today, self.today_rect()),
        ]
        .into_iter()
        .find_map(|(control, rect)| rect.contains(point).then_some(control))
    }

    pub(super) fn month_cells(&self) -> Vec<CalendarCell> {
        let first = CalendarDate::new(self.view_year, self.view_month, 1);
        let start_offset = weekday_monday0(first.year, first.month, first.day) as i32;
        let mut date = add_days(first, -start_offset);
        let mut cells = Vec::with_capacity(42);

        for _ in 0..42 {
            cells.push(CalendarCell {
                date,
                in_view_month: date.year == self.view_year && date.month == self.view_month,
            });
            date = add_days(date, 1);
        }

        cells
    }

    pub(super) fn date_rects(&self) -> Vec<(CalendarDate, bool, Rect)> {
        let grid = self.month_grid_rect();
        let cell_width = grid.width / 7.0;
        let cell_height = grid.height / 6.0;
        self.month_cells()
            .into_iter()
            .enumerate()
            .map(|(index, cell)| {
                let col = index % 7;
                let row = index / 7;
                (
                    cell.date,
                    cell.in_view_month,
                    Rect::new(
                        grid.x + col as f32 * cell_width,
                        grid.y + row as f32 * cell_height,
                        cell_width,
                        cell_height,
                    ),
                )
            })
            .collect()
    }

    pub(super) fn month_rects(&self) -> Vec<(u8, Rect)> {
        let grid = self.year_grid_rect();
        let cell_width = (grid.width - YEAR_CELL_GAP * 2.0) / 3.0;
        let cell_height = (grid.height - YEAR_CELL_GAP * 3.0) / 4.0;
        (1..=12)
            .map(|month| {
                let index = month - 1;
                let col = index % 3;
                let row = index / 3;
                (
                    month,
                    Rect::new(
                        grid.x + col as f32 * (cell_width + YEAR_CELL_GAP),
                        grid.y + row as f32 * (cell_height + YEAR_CELL_GAP),
                        cell_width,
                        cell_height,
                    ),
                )
            })
            .collect()
    }

    pub(super) fn date_at(&self, point: Point) -> Option<CalendarDate> {
        self.date_rects()
            .into_iter()
            .find_map(|(date, _, rect)| rect.contains(point).then_some(date))
    }

    pub(super) fn month_at(&self, point: Point) -> Option<u8> {
        self.month_rects()
            .into_iter()
            .find_map(|(month, rect)| rect.contains(point).then_some(month))
    }
}
