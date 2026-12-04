//! 不进入设置模型或 ApplicationAction 的通用瞬态密钥输入。
use super::*;
use crate::{Input, InputConfig, InputType, Point, TextAlign, TextBaseline};

pub(super) type ModelChange =
    fn(&mut EditorSettingsModel, &EditorSettingsModel) -> Result<(), String>;

/// 宿主直接提取一次；空白保留旧凭据，删除必须经过独立明确按钮。
pub enum EditorSecretEdit {
    Keep,
    Replace(String),
    Delete,
}
impl std::fmt::Debug for EditorSecretEdit {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Keep => "Keep",
            Self::Replace(_) => "Replace([REDACTED])",
            Self::Delete => "Delete",
        })
    }
}

pub(super) struct SecretField {
    pub(super) input: Input,
    label: String,
    delete: bool,
}

impl EditorSettingsWindow {
    /// 由宿主提供文案；通用窗口不认识服务商、系统凭据或网络协议。
    pub fn with_secret_field(
        mut self,
        label: impl Into<String>,
        placeholder: impl Into<String>,
    ) -> Self {
        self.secret = Some(SecretField {
            input: Input::new(InputConfig {
                input_type: InputType::Password,
                placeholder: placeholder.into(),
                max_length: Some(2560),
                ..Default::default()
            }),
            label: label.into(),
            delete: false,
        });
        self.configure_inspector();
        self
    }

    /// 纯模型联动由宿主解释，例如服务商选择后填写默认地址；不接触密钥草稿。
    pub fn with_model_change(mut self, callback: ModelChange) -> Self {
        self.model_change = Some(callback);
        self
    }

    /// 调用后草稿被清空；密钥绝不序列化进普通保存动作。
    pub fn take_secret_edit(&mut self) -> EditorSecretEdit {
        let Some(secret) = &mut self.secret else {
            return EditorSecretEdit::Keep;
        };
        if std::mem::take(&mut secret.delete) {
            return EditorSecretEdit::Delete;
        }
        let value = secret.input.value().trim().to_string();
        secret.input.set_value("");
        if value.is_empty() {
            EditorSecretEdit::Keep
        } else {
            EditorSecretEdit::Replace(value)
        }
    }

    pub(super) fn configure_secret(&mut self) {
        if let Some(secret) = &mut self.secret {
            secret.input.transform_mut().set_position(
                180.0,
                if self.leading_choice.is_some() {
                    110.0
                } else {
                    66.0
                },
            );
            secret
                .input
                .set_size((self.size.0 - 312.0).max(108.0), 32.0);
            secret
                .input
                .update_transform(&self.transform.world_transform);
        }
    }

    /// 系统保存失败时恢复原草稿，避免重复输入；仍不进入普通模型。
    pub fn restore_secret_edit(&mut self, edit: EditorSecretEdit) {
        if let Some(secret) = &mut self.secret {
            match edit {
                EditorSecretEdit::Keep => {}
                EditorSecretEdit::Replace(value) => {
                    secret.input.set_value(value);
                    secret.delete = false;
                }
                EditorSecretEdit::Delete => {
                    secret.input.set_value("");
                    secret.delete = true;
                }
            }
        }
    }

    pub(super) fn secret_delete_rect(&self) -> Rect {
        Rect::new(
            self.size.0 - 116.0,
            if self.leading_choice.is_some() {
                110.0
            } else {
                66.0
            },
            96.0,
            32.0,
        )
    }

    pub(super) fn handle_secret_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.secret.is_none() {
            return EventPropagation::Continue;
        }
        if event.is_primary_pointer_event(PointerPhase::Click)
            && self
                .transform
                .event_point_to_local(event)
                .is_some_and(|point| self.secret_delete_rect().contains(point))
        {
            let secret = self.secret.as_mut().unwrap();
            secret.delete = true;
            secret.input.set_value("");
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        let secret = self.secret.as_mut().unwrap();
        let result = Component::handle_event(&mut secret.input, ctx, event);
        if !secret.input.value().is_empty() {
            secret.delete = false;
        }
        result
    }

    pub(super) fn render_secret(&mut self, ctx: &mut UIRenderContext) {
        let rect = self.secret_delete_rect();
        let Some(secret) = &mut self.secret else {
            return;
        };
        ctx.push_clip(Rect::new(20.0, rect.y, 148.0, 32.0));
        ctx.draw_text(
            &secret.label,
            Point::new(20.0, rect.y + 16.0),
            TextAlign::Left,
            TextBaseline::Middle,
            ctx.theme.colors.text_primary,
            12.0,
        );
        ctx.pop_clip();
        Component::render(&mut secret.input, ctx);
        super::rendering::draw_button(ctx, rect, &t("editor.secret_remove"), false);
        ctx.push_clip(Rect::new(
            180.0,
            rect.y + 34.0,
            (self.size.0 - 200.0).max(1.0),
            26.0,
        ));
        ctx.draw_text(
            &t(if secret.delete {
                "editor.secret_remove_pending"
            } else {
                "editor.secret_keep_hint"
            }),
            Point::new(180.0, rect.y + 49.0),
            TextAlign::Left,
            TextBaseline::Middle,
            ctx.theme.colors.text_secondary,
            11.0,
        );
        ctx.pop_clip();
    }

    pub(super) fn reconcile_model(&mut self) {
        let Some(callback) = self.model_change else {
            return;
        };
        let mut current = self.current_model();
        if current.sections == self.model.sections {
            return;
        }
        let identity_changed = self.leading_choice_changed();
        let before = current.clone();
        match callback(&mut current, &self.model) {
            Ok(()) => {
                if identity_changed && let Some(secret) = &mut self.secret {
                    secret.input.set_value("");
                    secret.delete = false;
                }
                if current.sections != before.sections {
                    // 身份联动时丢弃旧身份的草稿，不迁移密钥输入。
                    if let Some(secret) = &mut self.secret {
                        secret.input.set_value("");
                        secret.delete = false;
                    }
                    self.inspector = self.presented_inspector(&current);
                    self.configure_inspector();
                }
                self.model = current;
                self.feedback = None;
            }
            Err(error) => self.set_feedback(Some(error)),
        }
    }
}
