use super::*;

impl FlexBox {
    pub fn layout_children(&mut self) {
        for _ in 0..2 {
            let had_bar = self.scroll.metrics().is_some();
            self.layout_pass();
            if had_bar == self.scroll.metrics().is_some() {
                break;
            }
            self.layout_dirty = true;
        }
    }

    fn layout_pass(&mut self) {
        if !self.layout_dirty {
            self.update_child_world_transforms();
            return;
        }
        let Some(prepare::Prepared {
            items,
            cross_sizes,
            lines,
            is_row,
            is_reverse,
            main_axis_auto,
            cross_axis_auto,
            container_main_size,
            mut container_cross_size,
            allow_wrap,
            main_gap,
            line_gap,
        }) = self.prepare_layout()
        else {
            self.update_child_world_transforms();
            return;
        };
        let mut resolved_lines = Vec::with_capacity(lines.len());
        for line_indices in &lines {
            let line_gap_total = if line_indices.len() > 1 {
                main_gap * (line_indices.len() - 1) as f32
            } else {
                0.0
            };
            let line_margin_total: f32 = line_indices
                .iter()
                .map(|&item_idx| {
                    let item = &items[item_idx];
                    item.margin_main_start + item.margin_main_end
                })
                .sum();
            let total_flex_basis: f32 = line_indices
                .iter()
                .map(|&item_idx| items[item_idx].flex_basis)
                .sum();
            let available_space = if main_axis_auto {
                total_flex_basis
            } else {
                container_main_size - line_gap_total - line_margin_total
            };
            let main_sizes = self.resolve_line_main_sizes(
                line_indices,
                &items,
                available_space,
                total_flex_basis,
                is_row,
            );
            let cross_size = line_indices
                .iter()
                .map(|&item_idx| {
                    let item = &items[item_idx];
                    cross_sizes[item_idx] + item.margin_cross_start + item.margin_cross_end
                })
                .fold(0.0_f32, f32::max);

            resolved_lines.push(ResolvedLine {
                item_indices: line_indices.clone(),
                main_sizes,
                available_space,
                cross_size,
            });
        }

        if cross_axis_auto {
            container_cross_size = resolved_lines
                .iter()
                .map(|line| line.cross_size)
                .sum::<f32>();
            if resolved_lines.len() > 1 {
                container_cross_size += line_gap * (resolved_lines.len() - 1) as f32;
            }
        }

        let (line_start, line_spacing) = if cross_axis_auto || resolved_lines.len() <= 1 {
            (0.0, line_gap)
        } else {
            let total_line_cross: f32 = resolved_lines.iter().map(|line| line.cross_size).sum();
            let total_line_gap = line_gap * (resolved_lines.len() - 1) as f32;
            let free_cross_space = container_cross_size - total_line_cross - total_line_gap;

            match self.align_content {
                AlignContent::FlexStart | AlignContent::Stretch => (0.0, line_gap),
                AlignContent::FlexEnd => (free_cross_space.max(0.0), line_gap),
                AlignContent::Center => ((free_cross_space / 2.0).max(0.0), line_gap),
                AlignContent::SpaceBetween => (
                    0.0,
                    line_gap + free_cross_space.max(0.0) / (resolved_lines.len() - 1) as f32,
                ),
                AlignContent::SpaceAround => {
                    let space = free_cross_space.max(0.0) / resolved_lines.len() as f32;
                    (space / 2.0, space)
                }
                AlignContent::SpaceEvenly => {
                    let space = free_cross_space.max(0.0) / (resolved_lines.len() + 1) as f32;
                    (space, space)
                }
            }
        };

        let padding_main_start = if is_row {
            self.padding.left
        } else {
            self.padding.top
        };
        let padding_cross_start = if is_row {
            self.padding.top
        } else {
            self.padding.left
        };
        let mut positions = vec![(0.0, 0.0); self.children.len()];
        let mut line_cursor = line_start;

        for line in &resolved_lines {
            let line_cross_origin = if allow_wrap && self.flex_wrap == FlexWrap::WrapReverse {
                (container_cross_size - line_cursor - line.cross_size).max(0.0)
            } else {
                line_cursor
            };
            let align_container_cross_size = if allow_wrap {
                line.cross_size
            } else {
                container_cross_size
            };
            let line_items: Vec<FlexItem> = line
                .item_indices
                .iter()
                .map(|&item_idx| items[item_idx].clone())
                .collect();
            let (main_start, item_spacing) = self.calculate_justify_layout(
                self.justify_content,
                line.available_space,
                &line.main_sizes,
                &line_items,
            );

            let mut ordered_slots: Vec<usize> = (0..line.item_indices.len()).collect();
            if is_reverse {
                ordered_slots.reverse();
            }

            let mut main_cursor = main_start;
            for (display_idx, &slot) in ordered_slots.iter().enumerate() {
                let item_idx = line.item_indices[slot];
                let item = &items[item_idx];
                let align = item.align_self.unwrap_or(match self.align_items {
                    AlignItems::FlexStart => FlexAlign::Start,
                    AlignItems::FlexEnd => FlexAlign::End,
                    AlignItems::Center => FlexAlign::Center,
                    AlignItems::Stretch => FlexAlign::Stretch,
                    AlignItems::Baseline => FlexAlign::Start,
                });

                let main_pos = main_cursor + item.margin_main_start + padding_main_start;
                let cross_pos = Self::calculate_align_position_static(
                    align,
                    align_container_cross_size,
                    cross_sizes[item_idx],
                    item.margin_cross_start,
                    item.margin_cross_end,
                ) + line_cross_origin
                    + padding_cross_start;

                positions[item.index] = if is_row {
                    (main_pos, cross_pos)
                } else {
                    (cross_pos, main_pos)
                };

                main_cursor +=
                    item.margin_main_start + line.main_sizes[slot] + item.margin_main_end;
                if display_idx + 1 < ordered_slots.len() {
                    main_cursor += item_spacing;
                }
            }

            line_cursor += line.cross_size;
            if !core::ptr::eq(line, resolved_lines.last().unwrap()) {
                line_cursor += line_spacing;
            }
        }

        for (child_index, child) in self.children.iter_mut().enumerate() {
            let (x, y) = positions[child_index];
            child.transform_mut().set_position(x, y);
        }

        self.measure_container_from_children(is_row);
        self.update_child_world_transforms();
        self.layout_dirty = false;
    }
}
