use super::*;

impl Container {
    pub(super) fn dispatch_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.layout_children();

        if self.scroll.handle_bar(&self.transform, ctx, event) {
            self.layout_children();
            return EventPropagation::Stop;
        }
        if self.overflow != Overflow::Visible && !self.scroll.contains_event(&self.transform, event)
        {
            for child in &mut self.children {
                crate::core::clear_component_hover_subtree(child.as_mut(), ctx);
            }
            return EventPropagation::Continue;
        }
        // 与绘制顺序严格相反：z-index 高者以及同层后声明者优先命中。
        let mut order = (0..self.children.len()).collect::<Vec<_>>();
        order.sort_by_key(|index| (self.children[*index].z_index(), *index));
        if event.is_pointer_event(crate::core::PointerPhase::Move) {
            let mut top_target_found = false;
            for index in order.iter().copied().rev() {
                if top_target_found {
                    crate::core::clear_component_hover_subtree(self.children[index].as_mut(), ctx);
                    continue;
                }
                if self.children[index].handle_event(ctx, event) == EventPropagation::Stop {
                    top_target_found = true;
                }
            }

            if !top_target_found {
                for index in order {
                    crate::core::clear_component_hover_subtree(self.children[index].as_mut(), ctx);
                }
            }

            return if top_target_found {
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            };
        }
        for index in order.into_iter().rev() {
            if self.children[index].handle_event(ctx, event) == EventPropagation::Stop {
                return EventPropagation::Stop;
            }
        }
        if self.scroll.handle_wheel(&self.transform, ctx, event) {
            self.layout_children();
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
