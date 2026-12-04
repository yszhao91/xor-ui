use super::*;

impl Container {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            padding: Padding::default(),
            background: None,
            border: None,
            direction: LayoutDirection::Vertical,
            spacing: 0.0,
            alignment: Alignment::Start,
            children: Vec::new(),
            overflow: Overflow::Auto,
            scroll: VerticalOverflow::default(),
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn with_padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    pub fn with_background(mut self, color: [f32; 4]) -> Self {
        self.background = Some(color);
        self
    }

    pub fn with_border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    pub fn with_direction(mut self, direction: LayoutDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn with_spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    pub fn with_alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    pub fn add_child(&mut self, child: Box<dyn Component>) {
        self.children.push(child);
    }

    pub fn get_child_positions(&self) -> Vec<(f32, f32)> {
        self.children
            .iter()
            .map(|child| child.transform().local_transform.translation())
            .collect()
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

    /// 显式覆盖默认垂直自动滚动。
    pub fn with_overflow(mut self, overflow: Overflow) -> Self {
        self.overflow = overflow;
        self
    }
    /// 当前实际垂直滚动位置。
    pub fn scroll_offset(&self) -> f32 {
        self.scroll.offset
    }
}
