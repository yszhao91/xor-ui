use super::*;

impl Container {
    fn layout_child_for_content_area(child: &mut Box<dyn Component>, content_area: Rect) {
        use crate::layout::flexbox::FlexBox;

        if let Some(flexbox) = child.as_any_mut().downcast_mut::<FlexBox>() {
            flexbox.set_available_size(content_area.width, content_area.height);
            flexbox.layout_children();
        } else {
            child.layout();
        }
    }

    fn get_content_area(&self) -> Rect {
        Rect {
            x: self.padding.left,
            y: self.padding.top,
            width: (self.size.0 - self.padding.left - self.padding.right).max(0.0),
            height: (self.size.1 - self.padding.top - self.padding.bottom).max(0.0),
        }
    }

    pub fn layout_children(&mut self) {
        for _ in 0..2 {
            let had_bar = self.scroll.metrics().is_some();
            self.layout_pass();
            if had_bar == self.scroll.metrics().is_some() {
                break;
            }
        }
    }

    fn layout_pass(&mut self) {
        let viewport = self.get_content_area();
        let mut content_area = viewport;
        if self.scroll.metrics().is_some() {
            content_area.width =
                (content_area.width - super::super::vertical_overflow::GUTTER).max(0.0);
        }

        match self.direction {
            LayoutDirection::Vertical => {
                let mut y = content_area.y;

                for child in &mut self.children {
                    Self::layout_child_for_content_area(child, content_area);
                    let child_bounds = child.local_bounds();
                    let mut x = content_area.x;

                    // 根据对齐方式调整位置和宽度
                    match self.alignment {
                        Alignment::Stretch => {}
                        Alignment::Center => {
                            x = content_area.x + (content_area.width - child_bounds.width) / 2.0;
                        }
                        Alignment::End => {
                            x = content_area.x + content_area.width - child_bounds.width;
                        }
                        Alignment::Start => {
                            // 默认左对齐
                        }
                    }

                    // 设置子组件的本地变换（相对于容器）
                    child.transform_mut().set_position(x, y);

                    y += child_bounds.height + self.spacing;
                }
            }
            LayoutDirection::Horizontal => {
                let mut x = content_area.x;

                for child in &mut self.children {
                    Self::layout_child_for_content_area(child, content_area);
                    let child_bounds = child.local_bounds();
                    let mut y = content_area.y;

                    // 根据对齐方式调整位置和高度
                    match self.alignment {
                        Alignment::Stretch => {}
                        Alignment::Center => {
                            y = content_area.y + (content_area.height - child_bounds.height) / 2.0;
                        }
                        Alignment::End => {
                            y = content_area.y + content_area.height - child_bounds.height;
                        }
                        Alignment::Start => {
                            // 默认顶对齐
                        }
                    }

                    // 可滚动正文不得把超高子项起点放到视口上方，否则零偏移无法到达它。
                    if matches!(self.overflow, Overflow::Auto | Overflow::Scroll) {
                        y = y.max(content_area.y);
                    }

                    // 设置子组件的本地变换（相对于容器）
                    child.transform_mut().set_position(x, y);

                    x += child_bounds.width + self.spacing;
                }
            }
        }

        // 更新所有子组件的世界变换
        let bottom = self
            .children
            .iter()
            .map(|child| {
                let (_, y) = child.transform().local_transform.translation();
                y + child.local_bounds().height
            })
            .fold(content_area.y, f32::max);
        self.scroll.configure(self.overflow, viewport, bottom);
        let world = self.scroll.world(self.transform.world_transform);
        for child in &mut self.children {
            child.transform_mut().update_world_transform(&world);
        }
    }
}
