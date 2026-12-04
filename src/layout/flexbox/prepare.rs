use super::*;
pub(super) struct Prepared {
    pub items: Vec<FlexItem>,
    pub cross_sizes: Vec<f32>,
    pub lines: Vec<Vec<usize>>,
    pub is_row: bool,
    pub is_reverse: bool,
    pub main_axis_auto: bool,
    pub cross_axis_auto: bool,
    pub container_main_size: f32,
    pub container_cross_size: f32,
    pub allow_wrap: bool,
    pub main_gap: f32,
    pub line_gap: f32,
}
impl FlexBox {
    pub(super) fn prepare_layout(&mut self) -> Option<Prepared> {
        let parent_width = self
            .available_size
            .map(|(w, _)| Self::finite_size(w))
            .unwrap_or_else(|| Self::finite_size(self.size.0));
        let parent_height = self
            .available_size
            .map(|(_, h)| Self::finite_size(h))
            .unwrap_or_else(|| Self::finite_size(self.size.1));

        match self.width {
            Dimension::Fixed(w) => self.size.0 = w,
            Dimension::Percent(p) => self.size.0 = parent_width * p / 100.0,
            Dimension::Auto => {}
        }

        match self.height {
            Dimension::Fixed(h) => self.size.1 = h,
            Dimension::Percent(p) => self.size.1 = parent_height * p / 100.0,
            Dimension::Auto => {}
        }

        self.size.0 = Self::resolve_dimension(self.width, parent_width, self.size.0);
        self.size.1 = Self::resolve_dimension(self.height, parent_height, self.size.1);

        if self.children.is_empty() {
            if self.width.is_auto() {
                self.size.0 = self.padding.left + self.padding.right;
            }
            if self.height.is_auto() {
                self.size.1 = self.padding.top + self.padding.bottom;
            }
            self.layout_dirty = false;
            return None;
        }

        let is_row = matches!(
            self.direction,
            FlexDirection::Row | FlexDirection::RowReverse
        );
        let is_reverse = matches!(
            self.direction,
            FlexDirection::RowReverse | FlexDirection::ColumnReverse
        );
        let main_axis_auto = if is_row {
            self.width.is_auto()
        } else {
            self.height.is_auto()
        };
        let cross_axis_auto = if is_row {
            self.height.is_auto()
        } else {
            self.width.is_auto()
        };

        let content_width = if self.width.is_auto() {
            parent_width - self.padding.left - self.padding.right
        } else {
            self.size.0 - self.padding.left - self.padding.right
        };
        let content_height = if self.height.is_auto() {
            parent_height - self.padding.top - self.padding.bottom
        } else {
            self.size.1 - self.padding.top - self.padding.bottom
        };

        let content_width = Self::finite_size(
            content_width
                - if self.scroll.metrics().is_some() {
                    super::super::vertical_overflow::GUTTER
                } else {
                    0.0
                },
        );
        let content_height = Self::finite_size(content_height);
        let container_main_size = if is_row {
            content_width
        } else {
            content_height
        };
        let container_cross_size = if is_row {
            content_height
        } else {
            content_width
        };

        for child in &mut self.children {
            if let Some(flexbox) = child.as_any_mut().downcast_mut::<FlexBox>() {
                flexbox.set_available_size(content_width, content_height);
                flexbox.layout_children();
            }
        }

        let items: Vec<FlexItem> = self
            .children
            .iter()
            .enumerate()
            .map(|(i, child)| {
                let bounds = child.local_bounds();
                let props = child.layout_props();
                let (margin_main_start, margin_main_end, margin_cross_start, margin_cross_end) =
                    if is_row {
                        (
                            props.margin.3,
                            props.margin.1,
                            props.margin.0,
                            props.margin.2,
                        )
                    } else {
                        (
                            props.margin.0,
                            props.margin.2,
                            props.margin.3,
                            props.margin.1,
                        )
                    };
                let default_flex_basis = if is_row { bounds.width } else { bounds.height };

                FlexItem {
                    index: i,
                    base_width: bounds.width,
                    base_height: bounds.height,
                    flex_grow: props.flex_grow,
                    flex_shrink: props.flex_shrink,
                    flex_basis: props.flex_basis.unwrap_or(default_flex_basis),
                    margin_main_start,
                    margin_main_end,
                    margin_cross_start,
                    margin_cross_end,
                    align_self: props.align_self,
                }
            })
            .collect();

        let main_gap = if is_row {
            self.column_gap
        } else {
            self.row_gap
        };
        let line_gap = if is_row {
            self.row_gap
        } else {
            self.column_gap
        };
        let base_main_sizes: Vec<f32> = items
            .iter()
            .map(|item| {
                let props = self.children[item.index].layout_props();
                Self::apply_size_constraints(item.flex_basis, props, is_row)
            })
            .collect();
        let cross_sizes: Vec<f32> = items
            .iter()
            .map(|item| {
                let props = self.children[item.index].layout_props();
                let base_cross_size = if is_row {
                    item.base_height
                } else {
                    item.base_width
                };
                Self::apply_size_constraints(base_cross_size, props, !is_row)
            })
            .collect();

        let allow_wrap = !main_axis_auto && self.flex_wrap != FlexWrap::NoWrap && items.len() > 1;
        let lines = self.partition_lines(
            &items,
            &base_main_sizes,
            container_main_size,
            main_gap,
            allow_wrap,
        );

        Some(Prepared {
            items,
            cross_sizes,
            lines,
            is_row,
            is_reverse,
            main_axis_auto,
            cross_axis_auto,
            container_main_size,
            container_cross_size,
            allow_wrap,
            main_gap,
            line_gap,
        })
    }
}
