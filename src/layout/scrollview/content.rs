use super::*;

impl ScrollView {
    /// 正文与滚动条不相互遮挡，命中和裁切使用相同槽位。
    pub(super) fn content_viewport(&self) -> Rect {
        let width = (self.size.0
            - if self.get_vertical_scrollbar_rect().is_some() {
                self.config.scrollbar.width
            } else {
                0.0
            })
        .max(0.0);
        let height = (self.size.1
            - if self.get_horizontal_scrollbar_rect().is_some() {
                self.config.scrollbar.width
            } else {
                0.0
            })
        .max(0.0);
        Rect::new(0.0, 0.0, width, height)
    }
    pub(super) fn scrolled_world_transform(&self) -> Transform2D {
        self.transform.world_transform * self.get_content_transform()
    }

    pub(super) fn set_child_world_transform(
        child: &mut Box<dyn Component>,
        parent_world: &Transform2D,
    ) {
        let local_transform = child.transform().local_transform;
        let transform = child.transform_mut();
        transform.world_transform = *parent_world * local_transform;
        transform.dirty = false;
    }

    pub(super) fn update_scrolled_child_transforms(&mut self) {
        let scrolled_world = self.scrolled_world_transform();
        for child in &mut self.children {
            Self::set_child_world_transform(child, &scrolled_world);
            child.layout();
        }
    }

    pub(super) fn event_local_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform.event_point_to_local(event)
    }

    pub(super) fn should_dispatch_to_children(&self, event: &UiEvent) -> bool {
        let Some(local_point) = self.event_local_point(event) else {
            return true;
        };

        self.content_viewport().contains(local_point)
    }

    pub(super) fn dispatch_event_to_children(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if !self.should_dispatch_to_children(event) {
            return EventPropagation::Continue;
        }

        self.update_scrolled_child_transforms();
        for child in self.children.iter_mut().rev() {
            if child.handle_event(ctx, event) == EventPropagation::Stop {
                return EventPropagation::Stop;
            }
        }
        EventPropagation::Continue
    }
}
