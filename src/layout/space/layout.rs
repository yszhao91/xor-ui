use super::*;

impl Space {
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
        let content_width = (self.size.0
            - if self.scroll.metrics().is_some() {
                super::super::vertical_overflow::GUTTER
            } else {
                0.0
            })
        .max(0.0);
        for child in &mut self.children {
            if let Some(flex) = child.as_any_mut().downcast_mut::<crate::layout::FlexBox>() {
                flex.set_available_size(content_width, self.size.1.max(0.0));
                flex.layout_children();
            } else {
                child.layout();
            }
        }
        let gap = self.space_size.space_to_pixels();
        let mut offset = 0.0;
        let max_cross_size = self
            .children
            .iter()
            .map(|child| {
                let bounds = child.local_bounds();
                match self.direction {
                    SpaceDirection::Horizontal => bounds.height,
                    SpaceDirection::Vertical => bounds.width,
                }
            })
            .fold(0.0f32, f32::max);
        let max_cross_size = if self.direction == SpaceDirection::Vertical {
            max_cross_size.min(content_width)
        } else {
            max_cross_size
        };

        for child in &mut self.children {
            let bounds = child.local_bounds();

            // 设置子组件位置
            match self.direction {
                SpaceDirection::Horizontal => {
                    let y = match self.align {
                        SpaceAlign::Start | SpaceAlign::Baseline => 0.0,
                        SpaceAlign::Center => (max_cross_size - bounds.height) / 2.0,
                        SpaceAlign::End => max_cross_size - bounds.height,
                    };
                    child.transform_mut().set_position(offset, y);
                    offset += bounds.width + gap;
                }
                SpaceDirection::Vertical => {
                    let x = match self.align {
                        SpaceAlign::Start | SpaceAlign::Baseline => 0.0,
                        SpaceAlign::Center => ((max_cross_size - bounds.width) / 2.0).max(0.0),
                        SpaceAlign::End => (max_cross_size - bounds.width).max(0.0),
                    };
                    child.transform_mut().set_position(x, offset);
                    offset += bounds.height + gap;
                }
            }
        }

        let viewport = self.local_bounds();
        let bottom = self
            .children
            .iter()
            .map(|child| {
                let (_, y) = child.transform().local_transform.translation();
                y + child.local_bounds().height
            })
            .fold(0.0, f32::max);
        self.scroll.configure(self.overflow, viewport, bottom);
        let world = self.scroll.world(self.transform.world_transform);
        for child in &mut self.children {
            child.transform_mut().update_world_transform(&world);
        }
    }
}
