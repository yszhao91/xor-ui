//! geometry：复用原类型和状态，保留原执行顺序。
use super::*;

impl Steps {
    pub(super) fn natural_height(&self) -> f32 {
        match self.config.direction {
            StepsDirection::Horizontal => self.size.1,
            StepsDirection::Vertical => (self.steps.len().max(1) as f32 * STEP_VERTICAL_HEIGHT
                + PADDING_Y * 2.0)
                .max(self.size.1),
        }
    }

    pub(super) fn effective_status(&self, index: usize) -> StepsStatus {
        let step_status = self
            .steps
            .get(index)
            .map(|step| step.status)
            .unwrap_or(StepsStatus::Wait);
        if step_status != StepsStatus::Wait {
            return step_status;
        }

        if index < self.config.current {
            StepsStatus::Finish
        } else if index == self.config.current {
            self.config.status
        } else {
            StepsStatus::Wait
        }
    }

    pub(super) fn step_layouts(&self) -> Vec<StepLayout> {
        if self.steps.is_empty() {
            return Vec::new();
        }

        match self.config.direction {
            StepsDirection::Horizontal => {
                let slot_width = self.size.0 / self.steps.len() as f32;
                self.steps
                    .iter()
                    .enumerate()
                    .map(|(index, _)| {
                        let slot_x = index as f32 * slot_width;
                        let icon = Rect::new(slot_x + PADDING_X, PADDING_Y, ICON_SIZE, ICON_SIZE);
                        let text = Rect::new(
                            icon.right() + 8.0,
                            PADDING_Y,
                            (slot_width - ICON_SIZE - PADDING_X - 14.0).max(48.0),
                            44.0,
                        );
                        let hit = Rect::new(slot_x, 0.0, slot_width, self.size.1);
                        let connector = (index + 1 < self.steps.len()).then_some(Rect::new(
                            icon.right() + 8.0,
                            icon.y + ICON_RADIUS - 1.0,
                            (slot_width - ICON_SIZE - PADDING_X - 18.0).max(0.0),
                            2.0,
                        ));
                        StepLayout {
                            index,
                            icon,
                            text,
                            hit,
                            connector,
                        }
                    })
                    .collect()
            }
            StepsDirection::Vertical => self
                .steps
                .iter()
                .enumerate()
                .map(|(index, _)| {
                    let y = PADDING_Y + index as f32 * STEP_VERTICAL_HEIGHT;
                    let icon = Rect::new(PADDING_X, y, ICON_SIZE, ICON_SIZE);
                    let text = Rect::new(
                        icon.right() + 10.0,
                        y - 1.0,
                        self.size.0 - icon.right() - PADDING_X - 10.0,
                        48.0,
                    );
                    let hit = Rect::new(0.0, y - 8.0, self.size.0, STEP_VERTICAL_HEIGHT);
                    let connector = (index + 1 < self.steps.len()).then_some(Rect::new(
                        icon.x + ICON_RADIUS - 1.0,
                        icon.bottom() + 4.0,
                        2.0,
                        (STEP_VERTICAL_HEIGHT - ICON_SIZE - 8.0).max(0.0),
                    ));
                    StepLayout {
                        index,
                        icon,
                        text,
                        hit,
                        connector,
                    }
                })
                .collect(),
        }
    }

    pub(super) fn step_at(&self, point: Point) -> Option<usize> {
        self.step_layouts()
            .into_iter()
            .find(|layout| layout.hit.contains(point))
            .map(|layout| layout.index)
    }
}
