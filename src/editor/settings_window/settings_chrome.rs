//! 设置页的导航与JSON视图状态；共享原设置模型、Inspector和宿主提交协议。
use super::*;
use crate::{Input, InputConfig, InputType};
pub(super) const RELOAD_ACTION: &str = "editor.window.settings.reload";
#[derive(Default)]
pub(super) struct SettingsChrome {
    pub json: Option<Input>,
    pub category_scroll: f32,
    pub hovered: Option<&'static str>,
}
pub(super) fn json_button(width: f32) -> Rect {
    Rect::new(width - 88., 14., 30., 28.)
}
pub(super) fn reload_button(width: f32) -> Rect {
    Rect::new(width - 50., 14., 30., 28.)
}
impl EditorSettingsWindow {
    pub(super) fn settings_page(&self) -> bool {
        self.presentation.is_none()
    }
    pub(super) fn categories_rect(&self) -> Rect {
        let body = self.inspector_rect();
        Rect::new(
            16.,
            body.y + 44.,
            if self.size.0 >= 700. { 174. } else { 0. },
            (body.height - 44.).max(0.),
        )
    }
    pub(super) fn configure_settings(&mut self) {
        let descriptions = self
            .model
            .sections
            .iter()
            .flat_map(|section| {
                section.fields.iter().map(|field| {
                    (
                        format!("{}/{}", section.key, field.key),
                        field.description.clone(),
                    )
                })
            })
            .collect();
        let category_navigation_visible = self.categories_rect().width > 0.;
        self.inspector
            .configure_settings_layout(descriptions, category_navigation_visible);
        if let Some(input) = &mut self.chrome.json {
            input.size = (self.size.0 - 32., (self.size.1 - 142.).max(1.));
            input.transform_mut().set_position(16., 72.);
            input.update_transform(&self.transform.world_transform);
        }
    }
    pub(super) fn toggle_settings_json(&mut self, ctx: &mut EventCtx) -> Result<(), String> {
        if let Some(input) = &self.chrome.json {
            if input.has_ime_preedit() {
                return Err(t("editor.documents.finish_ime"));
            }
            self.model = self.model.with_configuration_json(input.value())?;
            self.sync_leading_choice_value();
            self.chrome.json = None;
            self.inspector = self.presented_inspector(&self.model);
        } else {
            self.inspector.finish_pending_setting(ctx)?;
            drop(self.take_secret_edit());
            self.model = self.current_model();
            let mut config = InputConfig::new().value(self.model.configuration_json());
            config.input_type = InputType::Textarea;
            config.variant = crate::InputVariant::Borderless;
            config.max_length = Some(2 * 1024 * 1024);
            config.style = Some(
                crate::StyleProps::new()
                    .font_size(13.)
                    .padding(8.)
                    .border_radius(0.),
            );
            self.chrome.json = Some(Input::new(config));
        }
        self.feedback = None;
        self.configure_inspector();
        ctx.request_redraw();
        Ok(())
    }
    /// 重新载入只替换同作用域配置；当前输入控件与一次性凭据草稿不会被隐式提交。
    pub fn replace_settings_model(&mut self, model: EditorSettingsModel) {
        if model.kind != self.model.kind {
            return;
        }
        drop(self.take_secret_edit());
        self.model = model;
        self.chrome.json = None;
        self.sync_leading_choice_value();
        self.inspector = self.presented_inspector(&self.model);
        self.feedback = None;
        self.configure_inspector();
    }
    pub(super) fn handle_settings_chrome(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> bool {
        if !self.settings_page() {
            return false;
        }
        let local = self.transform.event_point_to_local(event);
        if event.is_pointer_event(PointerPhase::Move) {
            self.chrome.hovered = local.and_then(|p| {
                if json_button(self.size.0).contains(p) {
                    Some("json")
                } else if reload_button(self.size.0).contains(p) {
                    Some("reload")
                } else {
                    None
                }
            });
        }
        if let UiEvent::Wheel(wheel) = event
            && self.categories_rect().width > 0.
            && local.is_some_and(|p| self.categories_rect().contains(p))
        {
            let max = ((self.model.sections.len() + 1) as f32 * 26.
                - self.categories_rect().height)
                .max(0.);
            self.chrome.category_scroll =
                (self.chrome.category_scroll - wheel.delta_y * 26.).clamp(0., max);
            ctx.request_redraw();
            return true;
        }
        if event.is_primary_pointer_event(PointerPhase::Click)
            && let Some(point) = local
        {
            if json_button(self.size.0).contains(point) {
                if let Err(error) = self.toggle_settings_json(ctx) {
                    self.set_feedback(Some(error));
                }
                return true;
            }
            if reload_button(self.size.0).contains(point) {
                ctx.submit_action(ApplicationAction::new(RELOAD_ACTION).with_payload(
                    serde_json::to_string(&self.model.kind).expect("设置作用域可序列化"),
                ));
                return true;
            }
            let area = self.categories_rect();
            if self.chrome.json.is_none() && area.width > 0. && area.contains(point) {
                let index = ((point.y - area.y + self.chrome.category_scroll) / 26.) as usize;
                if index > self.model.sections.len() {
                    return true;
                }
                let category = if index == 0 {
                    None
                } else {
                    self.model
                        .sections
                        .get(index - 1)
                        .map(|section| section.key.clone())
                };
                if let Err(error) = self.inspector.filter_settings_category(category, ctx) {
                    self.set_feedback(Some(error));
                }
                ctx.request_redraw();
                return true;
            }
        }
        false
    }
}
