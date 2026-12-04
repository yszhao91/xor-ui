//! 宿主指定主要选择和高级字段；复用原 Select/Inspector，不引入业务类型。
use super::*;
use crate::{Point, Select, SelectConfig, SelectOption, TextAlign, TextBaseline};
pub(super) struct LeadingChoice {
    pub(super) select: Select,
    section: String,
    key: String,
    label: String,
}

impl EditorSettingsWindow {
    pub(super) fn sync_leading_choice_value(&mut self) {
        if let Some(leading) = &mut self.leading_choice
            && let Some(EditorSettingValue::Choice { selected, .. }) = self
                .model
                .sections
                .iter()
                .find(|section| section.key == leading.section)
                .and_then(|section| section.fields.iter().find(|field| field.key == leading.key))
                .map(|field| &field.value)
        {
            leading.select.set_value(selected);
        }
    }
    /// 把指定选项提到瞬态密钥之前，同一作者字段只保留一个选择控件。
    pub fn with_leading_choice(mut self, section: &str, key: &str) -> Self {
        if let Some(field) = self
            .model
            .sections
            .iter()
            .find(|item| item.key == section)
            .and_then(|item| item.fields.iter().find(|field| field.key == key))
            && let EditorSettingValue::Choice { selected, options } = &field.value
        {
            self.leading_choice = Some(LeadingChoice {
                select: Select::new(
                    SelectConfig::new().options(
                        options
                            .iter()
                            .map(|value| SelectOption::new(value, value))
                            .collect(),
                    ),
                )
                .value(selected),
                section: section.into(),
                key: key.into(),
                label: field.label.clone(),
            });
            self.inspector = self.presented_inspector(&self.model);
            self.configure_inspector();
        }
        self
    }

    /// 仅折叠展示，不删除字段、不改变属性身份、序列化或原设置校验。
    pub fn with_advanced_fields(mut self, title: impl Into<String>, paths: &[&str]) -> Self {
        self.advanced_title = title.into();
        self.advanced_fields = paths.iter().map(|value| (*value).into()).collect();
        self.inspector = self.presented_inspector(&self.model);
        self.configure_inspector();
        self
    }

    pub(super) fn presented_inspector(&self, model: &EditorSettingsModel) -> EditorInspector {
        let plain = inspector_from_model(model);
        let mut document = plain.session().document().clone();
        // 首要连接分组排在普通偏好前，作者模型和保存顺序保持原样。
        if let Some(leading) = &self.leading_choice {
            document
                .components
                .sort_by_key(|component| component.id != leading.section);
        }
        for component in &mut document.components {
            component.properties.retain(|property| {
                !self.leading_choice.as_ref().is_some_and(|leading| {
                    property.id == format!("{}/{}", leading.section, leading.key)
                })
            });
            for property in &mut component.properties {
                if self.advanced_fields.contains(&property.id) {
                    property.group = Some(crate::PropertyGridGroup::new(
                        "settings.advanced",
                        &self.advanced_title,
                        false,
                    ));
                }
            }
        }
        EditorInspector::new(InspectorSession::new(document))
    }

    pub(super) fn current_model(&self) -> EditorSettingsModel {
        let mut model = model_from_inspector(&self.model, &self.inspector);
        if let Some(leading) = &self.leading_choice
            && let Some(selected) = leading.select.selected_value()
            && let Some(field) = model
                .sections
                .iter_mut()
                .find(|item| item.key == leading.section)
                .and_then(|item| {
                    item.fields
                        .iter_mut()
                        .find(|field| field.key == leading.key)
                })
            && let EditorSettingValue::Choice {
                selected: value, ..
            } = &mut field.value
        {
            *value = selected.into();
        }
        model
    }

    pub(super) fn leading_choice_changed(&self) -> bool {
        let Some(leading) = &self.leading_choice else {
            return false;
        };
        let old = self
            .model
            .sections
            .iter()
            .find(|item| item.key == leading.section)
            .and_then(|item| item.fields.iter().find(|field| field.key == leading.key));
        matches!(old.map(|field| &field.value), Some(EditorSettingValue::Choice { selected, .. }) if Some(selected.as_str()) != leading.select.selected_value())
    }

    pub(super) fn render_leading_choice(&mut self, ctx: &mut UIRenderContext) {
        let Some(leading) = &mut self.leading_choice else {
            return;
        };
        leading.select.transform_mut().set_position(180.0, 66.0);
        leading.select.size = ((self.size.0 - 200.0).max(120.0), 32.0);
        leading
            .select
            .update_transform(&self.transform.world_transform);
        ctx.draw_text(
            &leading.label,
            Point::new(20.0, 82.0),
            TextAlign::Left,
            TextBaseline::Middle,
            ctx.theme.colors.text_primary,
            12.0,
        );
        Component::render(&mut leading.select, ctx);
    }
}
