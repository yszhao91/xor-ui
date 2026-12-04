//! 原设置窗口页脚动作；只投影原工具栏，模型校验及Writer仍由原入口负责。
use super::*;
use crate::{Toolbar, ToolbarConfig, ToolbarItem};

pub(super) fn toolbar() -> Toolbar {
    Toolbar::with_config(
        Vec::new(),
        ToolbarConfig {
            height: 30.,
            button_height: 30.,
            padding_x: 0.,
            gap: 10.,
            show_surface: false,
            keyboard_navigation: true,
            show_tooltips: true,
            ..Default::default()
        },
    )
}

impl EditorSettingsWindow {
    pub(super) fn configure_actions(&mut self) {
        let (cancel, save) = self.action_rects();
        let submit = self
            .presentation
            .as_ref()
            .map_or_else(|| t("common.save"), |(_, label)| label.clone());
        self.actions.set_items(vec![
            ToolbarItem::button("cancel", t("common.cancel"), cancel.width)
                .tooltip(t("common.cancel")),
            ToolbarItem::button("save", &submit, save.width)
                .tooltip(submit)
                .primary(),
        ]);
        self.actions.size = (save.right() - cancel.x, cancel.height);
        self.actions.transform.set_position(cancel.x, cancel.y);
        self.actions
            .update_transform(&self.transform.world_transform);
    }

    /// 只接原Runtime本次签发的精确Toolbar生命周期，不能误达隐藏的正文控件。
    pub(super) fn handle_action_focus(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        let target = match event {
            UiEvent::Focus(event) => &event.target_id,
            UiEvent::Blur(event) => &event.target_id,
            _ => return false,
        };
        if target != &self.actions.focus_id().to_string() || !ctx.is_runtime_focus_lifecycle(event)
        {
            return false;
        }
        Component::handle_event(&mut self.actions, ctx, event);
        true
    }

    pub(super) fn handle_actions(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        // Toolbar生命周期只由上方精确原Runtime资格入口投递。
        if matches!(event, UiEvent::Focus(_) | UiEvent::Blur(_)) {
            return false;
        }
        let original_focus = ctx.focused();
        if Component::handle_event(&mut self.actions, ctx, event) != EventPropagation::Stop {
            return false;
        }
        // 原手绘页脚不会抢走Input焦点。保留同调用栈真实FM所有者，避免Down先Blur
        // 清除IME预编辑，再在Up把旧值错误地当成已完成输入提交；不保存另一份焦点。
        if event.pointer_phase().is_some() {
            if let Some(id) = original_focus {
                ctx.request_focus(id);
            } else {
                ctx.clear_focus();
            }
        }
        match self.actions.take_clicked_key().as_deref() {
            // 取消整个作者表单无需让无效数字、JSON或预编辑通过保存校验。
            Some("cancel") => {
                ctx.submit_action(ApplicationAction::new(EDITOR_SETTINGS_CLOSE_ACTION));
            }
            Some("save") => self.submit_model(ctx),
            _ => {}
        }
        true
    }
}
