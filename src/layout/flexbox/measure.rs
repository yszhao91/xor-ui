use super::*;

impl FlexBox {
    pub(super) fn finite_size(value: f32) -> f32 {
        if value.is_finite() {
            value.max(0.0)
        } else {
            0.0
        }
    }

    pub(super) fn resolve_dimension(
        dimension: Dimension,
        parent_size: f32,
        current_size: f32,
    ) -> f32 {
        match dimension {
            Dimension::Fixed(value) => Self::finite_size(value),
            Dimension::Percent(percent) => {
                Self::finite_size(Self::finite_size(parent_size) * percent.max(0.0) / 100.0)
            }
            Dimension::Auto => Self::finite_size(current_size),
        }
    }

    pub(super) fn update_child_world_transforms(&mut self) {
        let viewport = Rect::new(
            self.padding.left,
            self.padding.top,
            Self::finite_size(self.size.0 - self.padding.left - self.padding.right),
            Self::finite_size(self.size.1 - self.padding.top - self.padding.bottom),
        );
        let bottom = self
            .children
            .iter()
            .map(|child| {
                let (_, y) = child.transform().local_transform.translation();
                y + child.local_bounds().height
            })
            .fold(viewport.y, f32::max);
        self.scroll.configure(self.overflow, viewport, bottom);
        let world = self.scroll.world(self.transform.world_transform);
        for child in &mut self.children {
            child.transform_mut().update_world_transform(&world);
        }
    }

    pub(super) fn partition_lines(
        &self,
        items: &[FlexItem],
        base_main_sizes: &[f32],
        container_main_size: f32,
        main_gap: f32,
        allow_wrap: bool,
    ) -> Vec<Vec<usize>> {
        if !allow_wrap {
            return vec![(0..items.len()).collect()];
        }

        let mut lines = Vec::new();
        let mut current_line = Vec::new();
        let mut current_line_used = 0.0;

        for (item_idx, item) in items.iter().enumerate() {
            let outer_main =
                base_main_sizes[item_idx] + item.margin_main_start + item.margin_main_end;
            let required_space = if current_line.is_empty() {
                outer_main
            } else {
                outer_main + main_gap
            };

            if !current_line.is_empty() && current_line_used + required_space > container_main_size
            {
                lines.push(current_line);
                current_line = vec![item_idx];
                current_line_used = outer_main;
            } else {
                current_line.push(item_idx);
                current_line_used += required_space;
            }
        }

        if !current_line.is_empty() {
            lines.push(current_line);
        }

        lines
    }

    pub(super) fn resolve_line_main_sizes(
        &self,
        line_indices: &[usize],
        items: &[FlexItem],
        available_space: f32,
        total_flex_basis: f32,
        is_row: bool,
    ) -> Vec<f32> {
        let free_space = available_space - total_flex_basis;

        if free_space > 0.0 {
            let total_grow: f32 = line_indices
                .iter()
                .map(|&item_idx| items[item_idx].flex_grow)
                .sum();
            if total_grow > 0.0 {
                return line_indices
                    .iter()
                    .map(|&item_idx| {
                        let item = &items[item_idx];
                        let props = self.children[item.index].layout_props();
                        let size = item.flex_basis + (free_space * item.flex_grow / total_grow);
                        Self::apply_size_constraints(size, props, is_row)
                    })
                    .collect();
            }
        } else if free_space < 0.0 {
            let total_shrink: f32 = line_indices
                .iter()
                .map(|&item_idx| {
                    let item = &items[item_idx];
                    item.flex_shrink * item.flex_basis
                })
                .sum();
            if total_shrink > 0.0 {
                return line_indices
                    .iter()
                    .map(|&item_idx| {
                        let item = &items[item_idx];
                        let props = self.children[item.index].layout_props();
                        let shrink_amount =
                            (-free_space) * (item.flex_shrink * item.flex_basis) / total_shrink;
                        let size = (item.flex_basis - shrink_amount).max(0.0);
                        Self::apply_size_constraints(size, props, is_row)
                    })
                    .collect();
            }
        }

        line_indices
            .iter()
            .map(|&item_idx| {
                let item = &items[item_idx];
                let props = self.children[item.index].layout_props();
                Self::apply_size_constraints(item.flex_basis, props, is_row)
            })
            .collect()
    }

    pub(super) fn measure_container_from_children(&mut self, is_row: bool) {
        if self.children.is_empty() {
            return;
        }

        let mut max_main = 0.0f32;
        let mut max_cross = 0.0f32;

        for child in self.children.iter() {
            let (x, y) = child.transform().local_transform.translation();
            let bounds = child.local_bounds();
            let props = child.layout_props();

            if is_row {
                max_main = max_main.max(x + bounds.width + props.margin.1);
                max_cross = max_cross.max(y + bounds.height + props.margin.2);
            } else {
                max_main = max_main.max(y + bounds.height + props.margin.2);
                max_cross = max_cross.max(x + bounds.width + props.margin.1);
            }
        }

        if is_row {
            if self.width.is_auto() {
                self.size.0 = max_main + self.padding.right;
            }
            if self.height.is_auto() {
                self.size.1 = max_cross + self.padding.bottom;
            }
        } else {
            if self.width.is_auto() {
                self.size.0 = max_cross + self.padding.right;
            }
            if self.height.is_auto() {
                self.size.1 = max_main + self.padding.bottom;
            }
        }
    }
}
