//! 原Toolbar取消与焦点身份更新；复用原按压/完成字段，不另设手势代次表。
use super::*;

impl Toolbar {
    /// 只读原按压/尾屏障，供复合容器回收已无释放资格的控件。
    pub(crate) fn has_pointer_activation(&self) -> bool {
        self.pressed_key.is_some() || self.completed_press_key.is_some()
    }

    /// 同原Renderer的真实焦点呈现资格，不用Tooltip悬停优先级推断焦点。
    pub(crate) fn focus_indicator_key(&self) -> Option<&str> {
        self.focused_key.as_deref().filter(|_| self.has_focus)
    }

    /// 只读原按钮按压/完成屏障；复合容器不能把其释放再解释为标题点击。
    pub(crate) fn owns_pointer_release(&self, event: &UiEvent) -> bool {
        (event.is_primary_pointer_event(PointerPhase::Up)
            || event.is_primary_pointer_event(PointerPhase::Click))
            && self.has_pointer_activation()
    }

    /// 取消尚未消费的动作；保已结束手势屏障，直到尾Click或下一实际Down。
    pub fn cancel_pending_activation(&mut self) -> bool {
        let pressed = self.pressed_key.take();
        let clicked = self.clicked_key.take().is_some();
        let changed = pressed.is_some() || clicked;
        if let Some(key) = pressed {
            self.completed_press_key = Some(key);
        }
        changed
    }

    /// 同原控件换宿主/页签时退出旧焦点资格，保原尾Click屏障与呈现目录。
    /// 新ID仍由原Runtime当前可见树注册；本方法不操作其它Runtime或Input。
    pub fn renew_interaction_identity(&mut self) {
        self.cancel_pending_activation();
        self.focus_id = crate::ComponentId::new_v4();
        self.focused_key = None;
        self.has_focus = false;
        self.hovered_key = None;
        self.keyboard_hint = false;
        self.tooltips_allowed = false;
    }
}
