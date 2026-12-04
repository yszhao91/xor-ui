use super::*;

impl ScrollView {
    fn layout_child_for_viewport(
        child: &mut Box<dyn Component>,
        viewport_width: f32,
        viewport_height: f32,
    ) {
        if let Some(flexbox) = child.as_any_mut().downcast_mut::<FlexBox>() {
            flexbox.set_available_size(viewport_width.max(0.0), viewport_height.max(0.0));
            flexbox.layout_children();
        } else {
            child.layout();
        }
    }

    pub fn new(config: ScrollViewConfig) -> Self {
        Self {
            id: crate::core::ComponentId::new_v4(),
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (0.0, 0.0),
            config,
            content_size: (0.0, 0.0),
            explicit_content_size: None,
            scroll_offset: Point::new(0.0, 0.0),
            target_scroll_offset: Point::new(0.0, 0.0),
            dragging_scrollbar: None,
            scrollbar_hover: None,
            scrollbar_visible_timer: 0.0,
            children: Vec::new(),
        }
    }

    pub fn with_bounds(config: ScrollViewConfig, x: f32, y: f32, width: f32, height: f32) -> Self {
        let mut sv = Self::new(config);
        sv.transform.set_position(x, y);
        sv.size = (width, height);
        sv
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn set_viewport(&mut self, viewport: Rect) {
        self.size = (viewport.width, viewport.height);
        self.transform.set_position(viewport.x, viewport.y);
        self.clamp_scroll();
    }

    pub fn set_content_size(&mut self, width: f32, height: f32) {
        let size = (width.max(0.0), height.max(0.0));
        self.explicit_content_size = Some(size);
        self.content_size = size;
        self.clamp_scroll();
    }

    pub fn add_child(&mut self, child: Box<dyn Component>) {
        self.children.push(child);
    }

    pub fn layout_children(&mut self) {
        for _ in 0..2 {
            let had_bar = self.get_vertical_scrollbar_rect().is_some();
            self.layout_pass();
            if had_bar == self.get_vertical_scrollbar_rect().is_some() {
                break;
            }
        }
    }

    fn layout_pass(&mut self) {
        let mut measured_width = self.size.0;
        let mut measured_height = self.size.1;
        let content_width = (self.size.0
            - if self.get_vertical_scrollbar_rect().is_some() {
                self.config.scrollbar.width
            } else {
                0.0
            })
        .max(0.0);

        for child in &mut self.children {
            Self::layout_child_for_viewport(child, content_width, self.size.1);
            child.update_transform(&self.transform.world_transform);

            let (x, y) = child.transform().local_transform.translation();
            let bounds = child.local_bounds();
            measured_width = measured_width.max((x + bounds.width).max(0.0));
            measured_height = measured_height.max((y + bounds.height).max(0.0));
        }

        self.content_size =
            if let Some((explicit_width, explicit_height)) = self.explicit_content_size {
                (
                    explicit_width.max(measured_width),
                    explicit_height.max(measured_height),
                )
            } else {
                (measured_width, measured_height)
            };
        self.clamp_scroll();
    }

    pub fn scroll_to(&mut self, x: f32, y: f32) {
        self.target_scroll_offset = Point::new(x, y);
        if !self.config.smooth_scroll {
            self.scroll_offset = self.target_scroll_offset;
        }
        self.clamp_scroll();
        self.scrollbar_visible_timer = 2.0;
    }

    pub fn scroll_by(&mut self, dx: f32, dy: f32) {
        self.scroll_to(
            self.target_scroll_offset.x + dx,
            self.target_scroll_offset.y + dy,
        );
    }

    pub(super) fn clamp_scroll(&mut self) {
        let max_x = (self.content_size.0 - self.size.0).max(0.0);
        let max_y = (self.content_size.1 - self.size.1).max(0.0);

        self.target_scroll_offset.x = self.target_scroll_offset.x.clamp(0.0, max_x);
        self.target_scroll_offset.y = self.target_scroll_offset.y.clamp(0.0, max_y);
        self.scroll_offset.x = self.scroll_offset.x.clamp(0.0, max_x);
        self.scroll_offset.y = self.scroll_offset.y.clamp(0.0, max_y);
    }

    pub fn update(&mut self, delta_time: f32) {
        if self.config.smooth_scroll {
            let lerp_factor = (10.0 * delta_time).clamp(0.0, 1.0);
            self.scroll_offset.x +=
                (self.target_scroll_offset.x - self.scroll_offset.x) * lerp_factor;
            self.scroll_offset.y +=
                (self.target_scroll_offset.y - self.scroll_offset.y) * lerp_factor;
        }

        // 更新滚动条可见性计时器
        if self.scrollbar_visible_timer > 0.0 {
            self.scrollbar_visible_timer -= delta_time;
        }
    }
}
