//! 双Canvas的产品装配与实际焦点查询；UI不持有渲染相机。
use super::*;
mod navigation;
impl EditorWorkbench {
    /// 读取当前Dock与模式决定的场景视口客户区矩形，不依赖Canvas的世界缓存。
    /// 与原指针/渲染复用同一内容区和视口规则；不修改最近渲染请求或触发回调。
    pub fn scene_canvas_world_rect(&self) -> Option<crate::Rect> {
        if self.game_exclusive || self.inline_play() {
            return None;
        }
        let panel = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(id, rect)| (id == "scene").then_some(rect))?;
        let viewport = self.read_state(|state| {
            // 此分支原render_panel绘制项目概览，并没有实际场景Canvas。
            if state.project_browser.enabled && state.scene_documents.documents.is_empty() {
                None
            } else {
                Some(Self::scene_viewport_rect(
                    Self::dock_content_rect(panel),
                    state,
                ))
            }
        })?;
        let parent = self.transform.world_transform;
        // 原Component::render/Canvas::render_content累计平移并原样保留尺寸。
        // 不经包围盒的加减往返，避免宽高产生新ULP；其它仿射布局不冒称匹配。
        if parent.m11 != 1. || parent.m12 != 0. || parent.m21 != 0. || parent.m22 != 1. {
            return None;
        }
        let (x, y) = self.transform.local_to_world(viewport.x, viewport.y);
        Some(crate::Rect::new(x, y, viewport.width, viewport.height))
    }
    /// 全屏借用同一个游戏画布，保留停靠树、工作区和作者布局。
    pub fn set_game_exclusive(&mut self, enabled: bool) -> bool {
        if self.game_exclusive == enabled || (enabled && self.mode != WorkbenchMode::Main) {
            return false;
        }
        self.game_exclusive = enabled;
        true
    }

    /// 当前场景页在编辑画布与运行画布之间切换，绝不增删标签或修改停靠布局。
    pub fn set_inline_play(&self, enabled: bool) -> bool {
        self.with_state(|s| {
            let changed = s.inline_play != enabled;
            s.inline_play = enabled;
            changed
        })
    }
    pub(in crate::editor::workbench) fn inline_play(&self) -> bool {
        self.read_state(|s| s.inline_play)
    }
    /// 配置游戏Canvas；生命周期仍由工作台持有。
    pub fn with_game_canvas_mut<R>(&self, update: impl FnOnce(&mut Canvas) -> R) -> R {
        let mut canvas = self
            .game_canvas
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        update(&mut canvas)
    }
    /// 根据真实UI焦点返回稳定Canvas身份，文本框或其他面板返回None。
    pub fn focused_canvas_id(&self, focused: Option<ComponentId>) -> Option<String> {
        let focused = focused?;
        for canvas in [&self.scene_canvas, &self.game_canvas] {
            let canvas = canvas
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if canvas.component_id() == focused {
                return Some(canvas.id().to_owned());
            }
        }
        None
    }
    pub(super) fn dispatch_game_canvas_event(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(rect) = (if self.game_exclusive {
            Some(Rect::new(0., 0., self.size.0, self.size.1))
        } else if self.inline_play() {
            self.dock_layout
                .get_active_panel_rects()
                .into_iter()
                .find_map(|(id, rect)| (id == "scene").then(|| Self::dock_content_rect(rect)))
        } else {
            None
        }) else {
            return EventPropagation::Continue;
        };
        let local = self.event_to_local(event);
        self.with_game_canvas_mut(|canvas| {
            if !local
                .as_ref()
                .and_then(UiEvent::pointer_position)
                .is_some_and(|point| rect.contains(point))
            {
                return EventPropagation::Continue;
            }
            panels::configure_scene_canvas(canvas, rect);
            canvas.update_transform(&self.transform.world_transform);
            canvas.synchronize_interaction_viewport();
            Component::handle_event(canvas, ctx, event)
        })
    }
}

#[cfg(test)]
mod navigation_tests;
#[cfg(test)]
mod tests;
