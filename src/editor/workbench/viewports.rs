//! 双Canvas的产品装配与实际焦点查询；UI不持有渲染相机。
use super::*;
mod navigation;
impl EditorWorkbench {
    /// 读取当前Dock与模式决定的场景视口客户区矩形，不依赖Canvas的世界缓存。
    /// 与原指针/渲染复用同一内容区和视口规则；不修改最近渲染请求或触发回调。
    pub fn scene_canvas_world_rect(&self) -> Option<crate::Rect> {
        if self.game_exclusive {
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
        if self.game_exclusive == enabled
            || (enabled && (!self.game_view_enabled || self.mode != WorkbenchMode::Main))
        {
            return false;
        }
        self.game_exclusive = enabled;
        true
    }

    /// 开启独立游戏面板，场景与游戏Canvas始终是不同组件。
    pub fn enable_game_view(&mut self) -> bool {
        self.game_view_enabled = true;
        if self.dock_layout.contains_tab_key("game") {
            return false;
        }
        let changed = self.attach_in_region(
            DockPanelTab::new("game", xor_ui::t("editor.game")),
            workspace::view_regions::ViewRegion::Editor,
        );
        if changed {
            // 首开和重置保留场景作者视图；已有保存树的活动游戏页不受影响。
            self.dock_layout.activate_tab_by_key("scene");
            self.dock_layout.layout();
        }
        changed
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
        } else {
            self.dock_layout
                .get_active_panel_rects()
                .into_iter()
                .find_map(|(id, rect)| (id == "game").then(|| Self::dock_content_rect(rect)))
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
