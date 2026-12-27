//! 覆盖层注册信息与组件侧控制器。

use uuid::Uuid;

use super::super::focus::ComponentId;
use super::super::renderer::{Rect, RenderLayer};
use super::context::EventCtx;

pub type OverlayId = Uuid;

/// 下拉菜单、Tooltip、Popover、右键菜单和模态窗口共享的运行时元数据。
#[derive(Debug, Clone, PartialEq)]
pub struct OverlaySpec {
    pub id: OverlayId,
    pub owner: ComponentId,
    pub bounds: Rect,
    pub close_on_outside_click: bool,
    pub close_on_escape: bool,
    pub close_on_tab: bool,
    pub close_on_window_blur: bool,
    pub modal: bool,
    /// 覆盖层在全局层叠上下文中的逻辑层级。
    pub z_index: i32,
    /// 覆盖层存在时是否阻止事件落到更低层内容。
    pub blocks_input_below: bool,
    pub focus_trap: Vec<ComponentId>,
}

impl OverlaySpec {
    pub fn new(owner: ComponentId, bounds: Rect) -> Self {
        Self {
            id: Uuid::new_v4(),
            owner,
            bounds,
            close_on_outside_click: true,
            close_on_escape: true,
            close_on_tab: true,
            close_on_window_blur: true,
            modal: false,
            z_index: RenderLayer::POPOVER.z_index(),
            blocks_input_below: true,
            focus_trap: Vec::new(),
        }
    }

    pub fn modal(mut self, focus_trap: Vec<ComponentId>) -> Self {
        self.modal = true;
        self.close_on_tab = false;
        self.z_index = RenderLayer::MODAL.z_index();
        self.blocks_input_below = true;
        self.close_on_window_blur = false;
        self.focus_trap = focus_trap;
        self
    }

    pub fn with_id(mut self, id: OverlayId) -> Self {
        self.id = id;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayTransition {
    None,
    Opened,
    Closed,
}

/// 组件持有的统一覆盖层控制器；组件只保存业务开关，注册与关闭策略由运行时负责。
#[derive(Debug, Clone)]
pub struct OverlayController {
    id: OverlayId,
    owner: ComponentId,
    close_on_outside_click: bool,
    close_on_escape: bool,
    close_on_tab: bool,
    close_on_window_blur: bool,
    modal: bool,
    z_index: i32,
    blocks_input_below: bool,
    focus_trap: Vec<ComponentId>,
}

impl Default for OverlayController {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayController {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            owner: Uuid::new_v4(),
            close_on_outside_click: true,
            close_on_escape: true,
            close_on_tab: true,
            close_on_window_blur: true,
            modal: false,
            z_index: RenderLayer::POPOVER.z_index(),
            blocks_input_below: true,
            focus_trap: Vec::new(),
        }
    }

    pub fn id(&self) -> OverlayId {
        self.id
    }

    pub fn owner(&self) -> ComponentId {
        self.owner
    }

    fn spec(&self, bounds: Rect) -> OverlaySpec {
        let mut spec = OverlaySpec::new(self.owner, bounds).with_id(self.id);
        spec.close_on_outside_click = self.close_on_outside_click;
        spec.close_on_escape = self.close_on_escape;
        spec.close_on_tab = self.close_on_tab;
        spec.close_on_window_blur = self.close_on_window_blur;
        spec.z_index = self.z_index;
        spec.blocks_input_below = self.blocks_input_below;
        if self.modal {
            spec = spec.modal(self.focus_trap.clone());
            // 保留调用者在 modal() 之后明确设置的策略。
            spec.close_on_tab = self.close_on_tab;
            spec.close_on_window_blur = self.close_on_window_blur;
        }
        spec
    }

    pub fn close_on_outside_click(mut self, close: bool) -> Self {
        self.close_on_outside_click = close;
        self
    }

    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    pub fn close_on_tab(mut self, close: bool) -> Self {
        self.close_on_tab = close;
        self
    }

    pub fn close_on_window_blur(mut self, close: bool) -> Self {
        self.close_on_window_blur = close;
        self
    }

    /// 视觉层与输入命中必须使用同一个 z-index。
    pub fn z_index(mut self, z_index: i32) -> Self {
        self.z_index = z_index;
        self
    }

    /// Tooltip 等纯展示层可以关闭输入屏障。
    pub fn blocks_input_below(mut self, blocks: bool) -> Self {
        self.blocks_input_below = blocks;
        self
    }

    pub fn modal(mut self, focus_trap: Vec<ComponentId>) -> Self {
        self.modal = true;
        self.close_on_tab = false;
        self.close_on_window_blur = false;
        self.focus_trap = focus_trap;
        self
    }

    pub fn set_owner(&mut self, owner: ComponentId) {
        self.owner = owner;
    }

    pub fn open(
        &self,
        ctx: &mut EventCtx,
        open: &mut bool,
        bounds: Rect,
        disabled: bool,
    ) -> OverlayTransition {
        if disabled || *open {
            return OverlayTransition::None;
        }
        *open = true;
        ctx.open_overlay(self.spec(bounds));
        ctx.request_redraw();
        OverlayTransition::Opened
    }

    /// 让运行时注册表与组件的持久 open 状态保持一致。
    pub fn reconcile(
        &self,
        ctx: &mut EventCtx,
        open: &mut bool,
        bounds: Rect,
        disabled: bool,
    ) -> OverlayTransition {
        let transition = self.synchronize(ctx, open);
        // 运行时可在键盘Escape预处理阶段先关闭弹层；此协调清掉其旧方向光标。
        if transition == OverlayTransition::Closed && self.blocks_input_below {
            ctx.set_cursor(super::super::CursorIcon::Default);
        }
        if *open && !disabled {
            if !ctx.is_overlay_open(self.id) {
                ctx.open_overlay(self.spec(bounds));
            } else {
                ctx.update_overlay_bounds(self.id, bounds);
            }
        } else if ctx.is_overlay_open(self.id) {
            ctx.close_overlay(self.id);
        }
        transition
    }

    pub fn close(&self, ctx: &mut EventCtx, open: &mut bool) -> OverlayTransition {
        if !*open {
            return OverlayTransition::None;
        }
        *open = false;
        ctx.close_overlay(self.id);
        ctx.request_redraw();
        OverlayTransition::Closed
    }

    pub fn toggle(
        &self,
        ctx: &mut EventCtx,
        open: &mut bool,
        bounds: Rect,
        disabled: bool,
    ) -> OverlayTransition {
        if disabled {
            OverlayTransition::None
        } else if *open {
            self.close(ctx, open)
        } else {
            self.open(ctx, open, bounds, false)
        }
    }

    pub fn synchronize(&self, ctx: &EventCtx, open: &mut bool) -> OverlayTransition {
        if *open && ctx.was_overlay_closed(self.id) {
            *open = false;
            OverlayTransition::Closed
        } else {
            OverlayTransition::None
        }
    }
}
