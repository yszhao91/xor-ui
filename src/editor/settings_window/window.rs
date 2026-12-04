//! 设置窗口的表单装配、尺寸和提交；选择状态由原Inspector独占。
use super::*;

impl EditorSettingsWindow {
    pub fn new(model: EditorSettingsModel, width: f32, height: f32) -> Self {
        let inspector = inspector_from_model(&model);
        let mut window = Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (width.max(420.0), height.max(360.0)),
            model,
            chrome: Default::default(),
            actions: actions::toolbar(),
            inspector,
            presentation: None,
            feedback: None,
            secret: None,
            model_change: None,
            leading_choice: None,
            advanced_fields: Vec::new(),
            advanced_title: String::new(),
        };
        window.configure_inspector();
        window
    }

    pub fn kind(&self) -> EditorSettingKind {
        self.model.kind
    }

    /// 复用属性表单承载宿主作者操作；领域目的及提交解释仍由宿主拥有。
    pub fn with_presentation(
        mut self,
        title: impl Into<String>,
        submit: impl Into<String>,
    ) -> Self {
        self.presentation = Some((title.into(), submit.into()));
        self.inspector.reset_settings_layout();
        self.configure_inspector();
        self
    }

    /// 在原表单保留用户输入并显示校验失败，避免只在主窗口日志中反馈。
    pub fn set_feedback(&mut self, message: Option<String>) {
        self.feedback = message.map(|message| {
            let capacity = ((self.size.0 - 40.) / 12.).max(1.) as usize;
            if message.chars().count() > capacity {
                format!(
                    "{}…",
                    message
                        .chars()
                        .take(capacity.saturating_sub(1))
                        .collect::<String>()
                )
            } else {
                message
            }
        });
    }

    pub fn set_size(&mut self, width: f32, height: f32) {
        self.size = (width.max(420.0), height.max(360.0));
        self.configure_inspector();
    }

    pub(super) fn inspector_rect(&self) -> Rect {
        let secret_height = if self.secret.is_some() { 78.0 } else { 0.0 }
            + if self.leading_choice.is_some() {
                44.0
            } else {
                0.0
            };
        Rect::new(
            if self.settings_page() && self.size.0 >= 700. {
                204.
            } else {
                16.
            },
            if self.settings_page() {
                72.0 + secret_height
            } else {
                58.0 + secret_height
            },
            self.size.0
                - if self.settings_page() && self.size.0 >= 700. {
                    220.
                } else {
                    32.
                },
            self.size.1 - 150.0 - secret_height,
        )
    }

    pub(super) fn action_rects(&self) -> (Rect, Rect) {
        let save = Rect::new(self.size.0 - 108.0, self.size.1 - 46.0, 88.0, 30.0);
        (Rect::new(save.x - 98.0, save.y, 88.0, 30.0), save)
    }

    pub(super) fn configure_inspector(&mut self) {
        if self.settings_page() {
            self.configure_settings();
        }
        self.configure_secret();
        self.configure_actions();
        let rect = self.inspector_rect();
        self.inspector.transform_mut().set_position(rect.x, rect.y);
        self.inspector.set_size(rect.width, rect.height);
        self.inspector
            .set_label_width((rect.width * 0.38).clamp(180., 340.));
        self.inspector
            .update_transform(&self.transform.world_transform);
    }

    pub(super) fn submit_model(&mut self, ctx: &mut EventCtx) {
        let model = if let Some(input) = &self.chrome.json {
            if input.has_ime_preedit() {
                self.set_feedback(Some(t("editor.documents.finish_ime")));
                return;
            }
            match self.model.with_configuration_json(input.value()) {
                Ok(mut model) => {
                    model.revision = self.model.revision.wrapping_add(1);
                    model
                }
                Err(error) => {
                    self.set_feedback(Some(error));
                    return;
                }
            }
        } else {
            if let Err(error) = self.inspector.finish_pending_setting(ctx) {
                self.set_feedback(Some(error));
                return;
            }
            self.current_model()
        };
        ctx.submit_action(
            ApplicationAction::new(EDITOR_SETTINGS_APPLY_ACTION).with_payload(
                serde_json::to_string(&model).expect("settings model is serializable"),
            ),
        );
    }

    pub(super) fn title(&self) -> String {
        if let Some((title, _)) = &self.presentation {
            return title.clone();
        }
        match self.model.kind {
            EditorSettingKind::Project => t("editor.project_settings"),
            EditorSettingKind::Editor => t("editor.editor_settings"),
        }
    }
}
