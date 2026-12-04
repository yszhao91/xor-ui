//! 无边框桌面窗口的标题栏机制；只发出窗口动作，由原生宿主执行。
use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::{
    ApplicationAction, ComponentId, EventCtx, FocusRegistration, KeyCode, LayoutProps,
    PointerPhase, Rect, Transform2D, UIRenderContext, UiEvent,
};
use crate::{Toolbar, ToolbarConfig, ToolbarItem, impl_component_layout_props};
mod native;
mod rendering;
#[cfg(test)]
mod tests;
pub use native::WinitWindowChromeHost;

/// 原生窗口动作协议。Close 必须交回应用原有的保存/关闭流程。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowChromeAction {
    Minimize,
    ToggleMaximize,
    Close,
    Drag,
}
impl WindowChromeAction {
    /// 稳定 UI 动作名；不承载创作命令或文档修改。
    pub fn action(self) -> ApplicationAction {
        ApplicationAction::new(match self {
            Self::Minimize => "xor.ui.window.minimize",
            Self::ToggleMaximize => "xor.ui.window.toggle_maximize",
            Self::Close => "xor.ui.window.close",
            Self::Drag => "xor.ui.window.drag",
        })
    }
    /// 未识别的动作返回 None，允许宿主继续交给其他动作所有者。
    pub fn from_action(action: &ApplicationAction) -> Option<Self> {
        Some(match action.name.as_str() {
            "xor.ui.window.minimize" => Self::Minimize,
            "xor.ui.window.toggle_maximize" => Self::ToggleMaximize,
            "xor.ui.window.close" => Self::Close,
            "xor.ui.window.drag" => Self::Drag,
            _ => return None,
        })
    }
}
/// 菜单与窗口控制共用的一行标题栏；菜单区域由宿主保留，不覆盖拖动槽。
pub struct WindowChrome {
    id: ComponentId,
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    buttons: Toolbar,
    drag_start: f32,
    focus_index: usize,
    focused: bool,
    maximized: bool,
    last_drag_down: Option<(web_time::Instant, crate::core::Point)>,
}
impl Default for WindowChrome {
    fn default() -> Self {
        Self {
            id: ComponentId::new_v4(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (0.0, 0.0),
            drag_start: 0.0,
            focus_index: 0,
            focused: false,
            maximized: false,
            last_drag_down: None,
            buttons: Toolbar::with_config(
                vec![
                    ToolbarItem::button("minimize", "", 44.0).tooltip(crate::t("window.minimize")),
                    ToolbarItem::button("maximize", "", 44.0).tooltip(crate::t("window.maximize")),
                    ToolbarItem::button("close", "", 44.0).tooltip(crate::t("window.close")),
                ],
                ToolbarConfig {
                    padding_x: 0.0,
                    gap: 0.0,
                    icon_size: 14.0,
                    show_surface: false,
                    appearance: crate::general::ToolbarAppearance::Quiet,
                    ..Default::default()
                },
            ),
        }
    }
}
impl WindowChrome {
    /// 同步原生窗口最大化状态，使还原符号与实际窗口一致。
    pub fn set_maximized(&mut self, maximized: bool) {
        self.maximized = maximized;
    }
    /// 三个窗口控制的固定逻辑宽度；布局必须为它们预留空间。
    pub const CONTROLS_WIDTH: f32 = 132.0;
    /// drag_start 为本地坐标的菜单末端；空白区域才允许拖动。
    pub fn set_bounds(&mut self, rect: Rect, drag_start: f32) {
        self.transform.set_position(rect.x, rect.y);
        self.size = (rect.width.max(0.0), rect.height.max(0.0));
        self.drag_start = drag_start.max(0.0);
        let left = (self.size.0 - Self::CONTROLS_WIDTH).max(0.0);
        self.buttons.transform.set_position(left, 0.0);
        self.buttons.size = (Self::CONTROLS_WIDTH, self.size.1);
        self.buttons.config.button_height = self.size.1;
        self.buttons.config.height = self.size.1;
        self.buttons
            .update_transform(&self.transform.world_transform);
    }
    /// 自动化/宿主读取实际世界命中矩形；不推测图标位置。
    pub fn action_rect(&self, action: WindowChromeAction) -> Option<Rect> {
        let key = match action {
            WindowChromeAction::Minimize => "minimize",
            WindowChromeAction::ToggleMaximize => "maximize",
            WindowChromeAction::Close => "close",
            WindowChromeAction::Drag => return None,
        };
        self.buttons
            .item_rect(key)
            .map(|rect| self.buttons.transform.local_rect_to_world(rect))
    }
    fn emit_button(&mut self, ctx: &mut EventCtx, key: &str) {
        let action = match key {
            "minimize" => WindowChromeAction::Minimize,
            "maximize" => WindowChromeAction::ToggleMaximize,
            _ => WindowChromeAction::Close,
        };
        ctx.submit_action(action.action());
        ctx.request_redraw();
    }
}
impl Component for WindowChrome {
    impl_component_layout_props!();
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn focus_registration(&self) -> Option<FocusRegistration> {
        (self.size.0 > 0.0 && self.size.1 > 0.0).then(|| FocusRegistration::new(self.id))
    }
    fn update_transform(&mut self, parent: &Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent);
        self.buttons
            .update_transform(&self.transform.world_transform);
        changed
    }
    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let focused = ctx.has_focus(self.id);
        if focused != self.focused {
            self.focused = focused;
            ctx.request_redraw();
        }
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_window_chrome(ctx);
    }
    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if ctx.has_focus(self.id)
            && let UiEvent::Keyboard(key) = event
            && key.is_down()
            && !key.ctrl
            && !key.alt
            && !key.meta
        {
            match key.key {
                KeyCode::Left => self.focus_index = (self.focus_index + 2) % 3,
                KeyCode::Right => self.focus_index = (self.focus_index + 1) % 3,
                KeyCode::Home => self.focus_index = 0,
                KeyCode::End => self.focus_index = 2,
                KeyCode::Enter | KeyCode::Space if !key.repeat => {
                    self.emit_button(ctx, ["minimize", "maximize", "close"][self.focus_index]);
                }
                _ => return EventPropagation::Continue,
            }
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        let result = self.buttons.handle_event(ctx, event);
        if let Some(key) = self.buttons.take_clicked_key() {
            self.emit_button(ctx, &key);
        }
        if result == EventPropagation::Stop {
            if event.is_primary_pointer_event(PointerPhase::Down) {
                ctx.request_focus(self.id);
            }
            return result;
        }
        let Some(point) = self.transform.event_point_to_local(event) else {
            return result;
        };
        let drag = Rect::new(
            self.drag_start,
            0.0,
            (self.size.0 - Self::CONTROLS_WIDTH - self.drag_start).max(0.0),
            self.size.1,
        );
        if drag.contains(point) {
            let action = if event.is_primary_pointer_event(PointerPhase::DoubleClick) {
                Some(WindowChromeAction::ToggleMaximize)
            } else if event.is_primary_pointer_event(PointerPhase::Down) {
                let now = web_time::Instant::now();
                let double = self.last_drag_down.take().is_some_and(|(time, previous)| {
                    now.duration_since(time).as_millis() <= 500
                        && (previous.x - point.x).abs() <= 4.0
                        && (previous.y - point.y).abs() <= 4.0
                });
                if double {
                    Some(WindowChromeAction::ToggleMaximize)
                } else {
                    self.last_drag_down = Some((now, point));
                    Some(WindowChromeAction::Drag)
                }
            } else {
                None
            };
            if let Some(action) = action {
                ctx.submit_action(action.action());
                return EventPropagation::Stop;
            }
        }
        result
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.buttons.cancel_pointer_interaction(ctx);
    }
    fn clear_hover_state(&mut self, ctx: &mut EventCtx) {
        self.buttons.clear_hover_state(ctx);
    }
}
