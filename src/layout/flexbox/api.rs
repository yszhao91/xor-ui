use super::*;

impl FlexBox {
    pub fn new(width: impl Into<Dimension>, height: impl Into<Dimension>) -> Self {
        let width_dim = width.into();
        let height_dim = height.into();
        let initial_width = match width_dim {
            Dimension::Fixed(value) => value,
            _ => 0.0,
        };
        let initial_height = match height_dim {
            Dimension::Fixed(value) => value,
            _ => 0.0,
        };

        Self {
            transform: ComponentTransform::default(),
            size: (initial_width, initial_height),
            width: width_dim,
            height: height_dim,
            layout_props: LayoutProps::default(),
            available_size: None,
            direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::FlexStart,
            align_content: AlignContent::Stretch,
            flex_wrap: FlexWrap::NoWrap,
            gap: 0.0,
            row_gap: 0.0,
            column_gap: 0.0,
            overflow: Overflow::Auto,
            padding: Padding::default(),
            background: None,
            border: None,
            children: Vec::new(),
            layout_dirty: true,
            scroll: VerticalOverflow::default(),
        }
    }

    pub fn direction(mut self, direction: FlexDirection) -> Self {
        self.direction = direction;
        self.align_items = match direction {
            FlexDirection::Row | FlexDirection::RowReverse => AlignItems::Center,
            FlexDirection::Column | FlexDirection::ColumnReverse => AlignItems::FlexStart,
        };
        self
    }

    pub fn justify_content(mut self, justify: JustifyContent) -> Self {
        self.justify_content = justify;
        self
    }

    pub fn align_items(mut self, align: AlignItems) -> Self {
        self.align_items = align;
        self
    }

    pub fn align_content(mut self, align: AlignContent) -> Self {
        self.align_content = align;
        self
    }

    pub fn flex_wrap(mut self, wrap: FlexWrap) -> Self {
        self.flex_wrap = wrap;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self.row_gap = gap;
        self.column_gap = gap;
        self
    }

    pub fn row_gap(mut self, gap: f32) -> Self {
        self.row_gap = gap;
        self
    }

    pub fn column_gap(mut self, gap: f32) -> Self {
        self.column_gap = gap;
        self
    }

    pub fn overflow(mut self, overflow: Overflow) -> Self {
        self.overflow = overflow;
        self
    }

    pub fn min_width(mut self, min_width: f32) -> Self {
        self.layout_props.min_width = Some(min_width);
        self
    }

    pub fn max_width(mut self, max_width: f32) -> Self {
        self.layout_props.max_width = Some(max_width);
        self
    }

    pub fn min_height(mut self, min_height: f32) -> Self {
        self.layout_props.min_height = Some(min_height);
        self
    }

    pub fn max_height(mut self, max_height: f32) -> Self {
        self.layout_props.max_height = Some(max_height);
        self
    }

    pub fn set_available_size(&mut self, width: f32, height: f32) {
        self.available_size = Some((Self::finite_size(width), Self::finite_size(height)));
        self.mark_layout_dirty();
    }

    pub fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    pub fn background(mut self, color: [f32; 4]) -> Self {
        self.background = Some(color);
        self
    }

    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    pub fn add_child(&mut self, child: Box<dyn Component>) {
        self.children.push(child);
        self.layout_dirty = true;
    }

    pub fn mark_layout_dirty(&mut self) {
        self.layout_dirty = true;
    }

    pub fn vertical(width: f32, height: f32) -> Self {
        Self::new(width, height).direction(FlexDirection::Column)
    }

    pub fn horizontal(width: f32, height: f32) -> Self {
        Self::new(width, height).direction(FlexDirection::Row)
    }

    pub fn get_child_local_position(&self, index: usize) -> Option<(f32, f32)> {
        self.children.get(index).map(|child| {
            let (x, y) = child.transform().local_transform.translation();
            (x, y)
        })
    }

    pub fn get_child_rects(&self) -> Vec<Rect> {
        self.children
            .iter()
            .map(|child| {
                let (x, y) = child.transform().local_transform.translation();
                let bounds = child.local_bounds();
                Rect::new(x, y, bounds.width, bounds.height)
            })
            .collect()
    }

    pub fn child_count(&self) -> usize {
        self.children.len()
    }
    /// 当前实际垂直滚动位置。
    pub fn scroll_offset(&self) -> f32 {
        self.scroll.offset
    }
}
