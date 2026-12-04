//! 工具页只拥有搜索/分类/收起与滚动；工具按钮/键盘交唯一原Toolbar处理。
use super::geometry::Hit;
use super::*;
use crate::core::{KeyCode, PointerPhase};
impl CommandShelf {
    /// 取消原标题按压仍保尾Click屏障；无pressed时不能覆盖已完成屏障。
    pub(super) fn cancel_header_press(&mut self) {
        if self.pressed.take().is_some() {
            self.completed_press = true;
        }
    }
    pub(super) fn activate_header(&mut self, hit: Hit, ctx: &mut EventCtx) {
        match hit {
            Hit::Category(value) => {
                self.select_category(value);
                self.offset = 0.0;
            }
            Hit::Group(value) => {
                if !self.collapsed.remove(&value) {
                    self.collapsed.insert(value);
                }
                self.collapsed_revision = self.collapsed_revision.wrapping_add(1);
            }
            Hit::Command(_) => return,
        }
        self.refresh_content();
        ctx.request_redraw();
    }
    pub(super) fn handle_shelf_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.handle_category_keyboard(ctx, event) {
            return EventPropagation::Stop;
        }
        self.reconcile_category_pointer(ctx, event);
        if ctx.has_focus(self.search.id())
            && !self.search.text_context_menu_is_open()
            && event.is_key_down(KeyCode::Enter)
            && self.search.ime_state.preedit.is_none()
        {
            if !matches!(event, UiEvent::Keyboard(key) if key.repeat)
                && let Some(index) = self
                    .matching_indices()
                    .into_iter()
                    .find(|index| !self.items[*index].disabled)
            {
                let key = self.items[index].action_id.clone();
                self.refresh_content();
                self.content.get_mut().toolbar.invoke_action(&key);
                self.consume_content_action(ctx);
            }
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        let query = self.search.value().to_string();
        let input = self.search.handle_event(ctx, event);
        if query != self.search.value() {
            self.offset = 0.0;
            ctx.request_redraw();
        }
        if input == EventPropagation::Stop {
            return input;
        }
        let layout = self.shelf_layout();
        if self.scrollbar.handle(
            &self.transform,
            CollectionViewport {
                bounds: layout.viewport,
                content_height: layout.content_height,
                wheel_step: 32.0,
            },
            &mut self.offset,
            ctx,
            event,
        ) {
            self.content.get_mut().toolbar.clear_hover_state(ctx);
            return EventPropagation::Stop;
        }
        // 标题在Up已重排；后续Click不能落入新位置上的正文按钮。
        if event.is_primary_pointer_event(PointerPhase::Click)
            && std::mem::take(&mut self.completed_press)
        {
            self.pressed = None;
            return EventPropagation::Stop;
        }
        let point = self.transform.event_point_to_local(event);
        let hit = point.and_then(|point| self.hit_at(point, &layout));
        // 分类保原Shelf所有者；组头已由其所在原Toolbar完整处理。
        let header = hit.filter(|hit| matches!(hit, Hit::Category(_)));
        // 原标题拥有的Down不能让Click-only按钮路径认领其尾事件。
        if event.is_primary_pointer_event(PointerPhase::Click)
            && let Some(pressed) = self.pressed.take()
        {
            if header.as_ref() == Some(&pressed) {
                self.activate_header(pressed, ctx);
            }
            return EventPropagation::Stop;
        }
        self.configure_content(&layout);
        let body_owns_release = self.content.get_mut().toolbar.owns_pointer_release(event);
        let body_result = self.content.get_mut().toolbar.handle_event(ctx, event);
        self.consume_content_action(ctx);
        if body_owns_release {
            return EventPropagation::Stop;
        }
        // 只有原Toolbar实际处理的导航/执行才显露焦点；取消键不能改变点击位置。
        if body_result == EventPropagation::Stop
            && matches!(event, UiEvent::Keyboard(key) if key.is_down()
                && matches!(key.key, KeyCode::Left | KeyCode::Right | KeyCode::Up
                    | KeyCode::Down | KeyCode::Home | KeyCode::End
                    | KeyCode::Enter | KeyCode::Space))
        {
            self.reveal_content_focus(layout.viewport.height);
            self.configure_content(&layout);
        }
        if event.is_key_down(KeyCode::Escape) {
            self.cancel_header_press();
        }
        if event.is_primary_pointer_event(PointerPhase::Down) {
            self.completed_press = false;
            self.pressed = header;
            if self.pressed.is_some() {
                ctx.request_focus(self.content.get_mut().toolbar.focus_id());
                ctx.request_redraw();
            }
        } else if event.is_primary_pointer_event(PointerPhase::Up) {
            if let Some(pressed) = self.pressed.take() {
                self.completed_press = true;
                if header.as_ref() == Some(&pressed) {
                    self.activate_header(pressed, ctx);
                }
            }
        } else if event.is_primary_pointer_event(PointerPhase::Click) {
            self.pressed = None;
            if let Some(header) = header {
                self.activate_header(header, ctx);
            }
        } else if event.is_pointer_event(PointerPhase::Leave) {
            self.cancel_header_press();
        }
        if point.is_some_and(|point| self.local_bounds().contains(point))
            || body_result == EventPropagation::Stop
        {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
