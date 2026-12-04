use super::*;

impl FlexBox {
    pub(super) fn calculate_justify_layout(
        &self,
        justify: JustifyContent,
        container_size: f32,
        sizes: &[f32],
        items: &[FlexItem],
    ) -> (f32, f32) {
        let total_size: f32 = sizes.iter().sum();
        let total_margin: f32 = items
            .iter()
            .map(|item| item.margin_main_start + item.margin_main_end)
            .sum();
        let gap = if sizes.len() > 1 {
            let is_row = matches!(
                self.direction,
                FlexDirection::Row | FlexDirection::RowReverse
            );
            if is_row {
                self.column_gap
            } else {
                self.row_gap
            }
        } else {
            0.0
        };
        let used_space = total_size + total_margin;
        let free_space = container_size - used_space;

        match justify {
            JustifyContent::FlexStart => (0.0, gap),
            JustifyContent::FlexEnd => (free_space.max(0.0), gap),
            JustifyContent::Center => ((free_space / 2.0).max(0.0), gap),
            JustifyContent::SpaceBetween => {
                if sizes.len() > 1 {
                    (0.0, gap + free_space.max(0.0) / (sizes.len() - 1) as f32)
                } else {
                    (0.0, 0.0)
                }
            }
            JustifyContent::SpaceAround => {
                if !sizes.is_empty() {
                    let space = free_space.max(0.0) / sizes.len() as f32;
                    (space / 2.0, space)
                } else {
                    (0.0, 0.0)
                }
            }
            JustifyContent::SpaceEvenly => {
                if !sizes.is_empty() {
                    let space = free_space.max(0.0) / (sizes.len() + 1) as f32;
                    (space, space)
                } else {
                    (0.0, 0.0)
                }
            }
        }
    }

    pub(super) fn calculate_align_position_static(
        align: FlexAlign,
        container_size: f32,
        item_size: f32,
        margin_start: f32,
        margin_end: f32,
    ) -> f32 {
        match align {
            FlexAlign::Start => margin_start,
            FlexAlign::End => (container_size - item_size - margin_end).max(margin_start),
            FlexAlign::Center => {
                let available = container_size - item_size - margin_start - margin_end;
                margin_start + (available / 2.0).max(0.0)
            }
            FlexAlign::Stretch => margin_start,
        }
    }

    pub(super) fn apply_size_constraints(
        size: f32,
        props: &LayoutProps,
        is_main_axis_width: bool,
    ) -> f32 {
        let (min_constraint, max_constraint) = if is_main_axis_width {
            (props.min_width, props.max_width)
        } else {
            (props.min_height, props.max_height)
        };

        let mut constrained_size = size;
        if let Some(min) = min_constraint {
            constrained_size = constrained_size.max(min);
        }
        if let Some(max) = max_constraint {
            constrained_size = constrained_size.min(max);
        }
        constrained_size
    }
}
