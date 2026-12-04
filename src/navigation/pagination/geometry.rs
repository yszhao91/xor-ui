//! geometry：复用原类型和状态，保留原执行顺序。
use super::*;

impl Pagination {
    pub(super) fn slots(&self) -> Vec<PageSlot> {
        let page_count = self.page_count();
        let current = self.config.current;
        if page_count <= 7 {
            return (1..=page_count).map(PageSlot::Page).collect();
        }

        let mut pages = Vec::new();
        pages.push(PageSlot::Page(1));

        let start = current.saturating_sub(1).max(2);
        let end = (current + 1).min(page_count - 1);

        if start > 2 {
            pages.push(PageSlot::Ellipsis);
        }
        for page in start..=end {
            pages.push(PageSlot::Page(page));
        }
        if end < page_count - 1 {
            pages.push(PageSlot::Ellipsis);
        }

        pages.push(PageSlot::Page(page_count));
        pages
    }

    pub(super) fn slot_width(slot: PageSlot) -> f32 {
        match slot {
            PageSlot::Page(_) => BUTTON_SIZE,
            PageSlot::Ellipsis => ELLIPSIS_WIDTH,
        }
    }

    pub(super) fn natural_width(&self) -> f32 {
        let page_slots_width: f32 = self.slots().into_iter().map(Self::slot_width).sum::<f32>()
            + BUTTON_GAP * self.slots().len().saturating_sub(1) as f32;

        BUTTON_SIZE * 2.0
            + BUTTON_GAP * 2.0
            + page_slots_width
            + if self.config.show_total {
                TOTAL_WIDTH + BUTTON_GAP
            } else {
                0.0
            }
            + if self.config.show_size_changer {
                self.page_size_options.len() as f32 * (SIZE_BUTTON_WIDTH + BUTTON_GAP)
            } else {
                0.0
            }
    }

    pub(super) fn target_rects(&self) -> Vec<(PaginationTarget, Rect)> {
        let mut x = 0.0;
        let mut rects = Vec::new();

        if self.config.show_total {
            x += TOTAL_WIDTH + BUTTON_GAP;
        }

        rects.push((
            PaginationTarget::Prev,
            Rect::new(x, 1.0, BUTTON_SIZE, BUTTON_SIZE),
        ));
        x += BUTTON_SIZE + BUTTON_GAP;

        for slot in self.slots() {
            match slot {
                PageSlot::Page(page) => {
                    rects.push((
                        PaginationTarget::Page(page),
                        Rect::new(x, 1.0, BUTTON_SIZE, BUTTON_SIZE),
                    ));
                    x += BUTTON_SIZE + BUTTON_GAP;
                }
                PageSlot::Ellipsis => {
                    rects.push((
                        PaginationTarget::Ellipsis,
                        Rect::new(x, 1.0, ELLIPSIS_WIDTH, BUTTON_SIZE),
                    ));
                    x += ELLIPSIS_WIDTH + BUTTON_GAP;
                }
            }
        }

        rects.push((
            PaginationTarget::Next,
            Rect::new(x, 1.0, BUTTON_SIZE, BUTTON_SIZE),
        ));
        x += BUTTON_SIZE + BUTTON_GAP;

        if self.config.show_size_changer {
            for option in &self.page_size_options {
                rects.push((
                    PaginationTarget::PageSize(*option),
                    Rect::new(x, 1.0, SIZE_BUTTON_WIDTH, BUTTON_SIZE),
                ));
                x += SIZE_BUTTON_WIDTH + BUTTON_GAP;
            }
        }

        rects
    }

    pub(super) fn target_at(&self, point: Point) -> Option<PaginationTarget> {
        self.target_rects()
            .into_iter()
            .find_map(|(target, rect)| rect.contains(point).then_some(target))
    }

    pub(super) fn is_target_disabled(&self, target: PaginationTarget) -> bool {
        match target {
            PaginationTarget::Prev => self.config.current <= 1,
            PaginationTarget::Next => self.config.current >= self.page_count(),
            PaginationTarget::Page(page) => page == self.config.current,
            PaginationTarget::PageSize(size) => size == self.config.page_size,
            PaginationTarget::Ellipsis => true,
        }
    }
}
