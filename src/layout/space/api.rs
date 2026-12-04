use super::*;

impl Space {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            children: Vec::new(),
            direction: SpaceDirection::Horizontal,
            space_size: Size::Small,
            align: SpaceAlign::Start,
            overflow: Overflow::Auto,
            scroll: VerticalOverflow::default(),
        }
    }

    pub fn direction(mut self, direction: SpaceDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.space_size = size;
        self
    }

    pub fn align(mut self, align: SpaceAlign) -> Self {
        self.align = align;
        self
    }

    pub fn add_child(mut self, child: Box<dyn Component>) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: Vec<Box<dyn Component>>) -> Self {
        self.children = children;
        self
    }

    pub fn layout_props(mut self, props: LayoutProps) -> Self {
        self.layout_props = props;
        self
    }

    pub fn get_child_positions(&self) -> Vec<(f32, f32)> {
        self.children
            .iter()
            .map(|child| child.transform().local_transform.translation())
            .collect()
    }

    /// 显式覆盖默认垂直自动滚动。
    pub fn overflow(mut self, overflow: Overflow) -> Self {
        self.overflow = overflow;
        self
    }
    /// 当前实际垂直滚动位置。
    pub fn scroll_offset(&self) -> f32 {
        self.scroll.offset
    }
}
