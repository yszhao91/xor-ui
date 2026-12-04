//! Modal 对话框组件
//!
//! 模态对话框，需要用户处理事务，又不希望跳转页面以致打断工作流程时使用。

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::renderer::{Point, Rect, UIRenderContext};
use crate::core::{
    ComponentId, EventCtx, KeyCode, OverlayController, OverlayTransition, OverlayWindowController,
    PointerPhase, RenderLayer, SemanticIcon, TextAlign, TextBaseline, UiEvent,
};
use crate::general::button::ButtonType;
use crate::impl_component_layout_props;

/// Modal 配置
#[derive(Debug, Clone)]
pub struct ModalConfig {
    /// 标题
    pub title: String,
    /// 内容
    pub content: String,
    /// 宽度
    pub width: f32,
    /// 垂直居中展示
    pub centered: bool,
    /// 是否显示右上角的关闭按钮
    pub closable: bool,
    /// 是否允许从标题栏拖动窗口
    pub draggable: bool,
    /// 是否展示遮罩
    pub mask: bool,
    /// 点击蒙层是否允许关闭
    pub mask_closable: bool,
    /// 是否支持键盘 esc 关闭
    pub keyboard: bool,
    /// 确认按钮文字
    pub ok_text: String,
    /// 取消按钮文字
    pub cancel_text: String,
    /// 确认按钮类型
    pub ok_type: ButtonType,
    /// 确定按钮 loading
    pub confirm_loading: bool,
    /// 底部内容
    pub footer: Option<ModalFooter>,
    /// z-index
    pub z_index: i32,
}

impl Default for ModalConfig {
    fn default() -> Self {
        Self {
            title: String::new(),
            content: String::new(),
            width: 520.0,
            centered: false,
            closable: true,
            draggable: true,
            mask: true,
            mask_closable: true,
            keyboard: true,
            ok_text: "确定".to_string(),
            cancel_text: "取消".to_string(),
            ok_type: ButtonType::Primary,
            confirm_loading: false,
            footer: Some(ModalFooter::Default),
            z_index: 1000,
        }
    }
}

/// Modal 底部配置
#[derive(Debug, Clone)]
pub enum ModalFooter {
    /// 默认底部（确定和取消按钮）
    Default,
    /// 自定义按钮列表
    Custom(Vec<FooterButton>),
    /// 无底部
    None,
}

/// 底部按钮配置
#[derive(Debug, Clone)]
pub struct FooterButton {
    pub text: String,
    pub button_type: ButtonType,
    pub loading: bool,
    pub disabled: bool,
}

/// Modal 类型
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModalType {
    /// 默认对话框
    Default,
    /// 信息提示
    Info,
    /// 成功提示
    Success,
    /// 错误提示
    Error,
    /// 警告提示
    Warning,
    /// 确认对话框
    Confirm,
}

/// Modal 函数式调用的配置
#[derive(Debug, Clone)]
pub struct ModalFuncProps {
    pub title: String,
    pub content: String,
    pub ok_text: String,
    pub cancel_text: String,
    pub ok_type: ButtonType,
    pub centered: bool,
    pub closable: bool,
    pub keyboard: bool,
    pub mask_closable: bool,
}

impl Default for ModalFuncProps {
    fn default() -> Self {
        Self {
            title: String::new(),
            content: String::new(),
            ok_text: "确定".to_string(),
            cancel_text: "取消".to_string(),
            ok_type: ButtonType::Primary,
            centered: false,
            closable: false,
            keyboard: true,
            mask_closable: false,
        }
    }
}

/// Modal 组件
#[derive(Debug, Clone)]
pub struct Modal {
    config: ModalConfig,
    modal_type: ModalType,
    open: bool,

    // 交互状态
    hover_ok: bool,
    hover_cancel: bool,
    hover_close: bool,
    hover_mask: bool,
    hover_custom_buttons: Vec<bool>,

    // 位置信息
    ok_button_rect: Option<Rect>,
    cancel_button_rect: Option<Rect>,
    close_button_rect: Option<Rect>,
    custom_button_rects: Vec<Rect>,
    mask_rect: Option<Rect>,
    modal_rect: Option<Rect>,
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    overlay: OverlayController,
    window: OverlayWindowController,
    last_action: ModalAction,
}

/// Modal 操作结果
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModalAction {
    None,
    Ok,
    Cancel,
    Close,
    Custom(usize),
}

impl Modal {
    /// 设置打开状态
    pub fn set_open(&mut self, open: bool) {
        if open && !self.open {
            self.window.reset_position();
        }
        self.open = open;
        self.last_action = ModalAction::None;
        if !open {
            self.clear_interaction_state();
        }
    }

    /// 获取打开状态
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width.max(1.0), height.max(1.0));
        self
    }

    /// 测试只借原绘制产生的实际按钮矩形，不另建Footer布局。
    #[cfg(test)]
    pub(crate) fn custom_button_rect_for_test(&self, index: usize) -> Option<Rect> {
        self.custom_button_rects
            .get(index)
            .map(|rect| self.transform.local_rect_to_world(*rect))
    }

    pub fn take_action(&mut self) -> ModalAction {
        std::mem::replace(&mut self.last_action, ModalAction::None)
    }

    /// 设置确认按钮加载状态
    pub fn set_confirm_loading(&mut self, loading: bool) {
        self.config.confirm_loading = loading;
    }

    fn initial_dialog_rect(&self) -> Rect {
        let width = self.config.width.min((self.size.0 - 16.0).max(1.0));
        let height = 300.0_f32.min((self.size.1 - 16.0).max(1.0));
        let y = if self.config.centered {
            (self.size.1 - height) / 2.0
        } else {
            100.0
        };
        Rect::new((self.size.0 - width) / 2.0, y, width, height)
    }

    fn dialog_rect(&self) -> Rect {
        self.window
            .placed_rect(self.initial_dialog_rect(), self.size)
    }

    fn title_bar_rect(&self) -> Rect {
        let dialog = self.dialog_rect();
        let close_space = if self.config.closable { 54.0 } else { 0.0 };
        Rect::new(
            dialog.x,
            dialog.y,
            (dialog.width - close_space).max(0.0),
            56.0_f32.min(dialog.height),
        )
    }
}

#[cfg(test)]
mod tests;

#[path = "modal/footer.rs"]
mod footer;
#[path = "modal/interaction.rs"]
mod interaction;
#[path = "modal/painting.rs"]
mod painting;

#[path = "modal/component_contract.rs"]
mod component_contract;

#[path = "modal/configuration.rs"]
mod configuration;
