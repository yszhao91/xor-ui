//! 工具面板快照的结构校验。

use std::collections::HashSet;
use std::error::Error;
use std::fmt;

use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorToolPanelContractError {
    pub path: String,
    pub message: String,
}

impl EditorToolPanelContractError {
    fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for EditorToolPanelContractError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.path, self.message)
    }
}

impl Error for EditorToolPanelContractError {}

impl EditorToolPanelModel {
    /// 在模型进入 retained-mode 状态前校验稳定标识、字段值和表格选择。
    pub fn validate(&self) -> Result<(), EditorToolPanelContractError> {
        valid_id(&self.panel_id, "panel_id")?;
        non_empty(&self.title, "title")?;

        let mut section_ids = HashSet::new();
        let mut value_ids = HashSet::new();
        let mut table_ids = HashSet::new();
        let mut diagnostic_targets = Vec::new();

        for section in &self.sections {
            valid_id(&section.id, "sections[].id")?;
            unique(&mut section_ids, section.id.as_str(), "sections[].id")?;
            non_empty(&section.title, "sections[].title")?;
            if section.collapsed && !section.collapsible {
                return Err(EditorToolPanelContractError::new(
                    section.id.to_string(),
                    "不可折叠的 section 不能处于折叠状态",
                ));
            }
            for item in &section.items {
                match item {
                    EditorToolPanelItem::ReadOnlyText(text) => {
                        non_empty(&text.text, "read_only_text.text")?;
                    }
                    EditorToolPanelItem::Field(field) => {
                        validate_field(field, &mut value_ids)?;
                    }
                    EditorToolPanelItem::Table(table) => {
                        validate_table(table, &mut table_ids)?;
                    }
                    EditorToolPanelItem::Diagnostics(items) => {
                        for diagnostic in items {
                            non_empty(&diagnostic.code, "diagnostics[].code")?;
                            non_empty(&diagnostic.message, "diagnostics[].message")?;
                            if let Some(target) = &diagnostic.target_value_id {
                                diagnostic_targets.push(target.clone());
                            }
                        }
                    }
                    EditorToolPanelItem::Task(task) => {
                        valid_id(&task.id, "tasks[].id")?;
                        non_empty(&task.label, "tasks[].label")?;
                        non_empty(&task.message, "tasks[].message")?;
                        if task.progress.is_some_and(|value| {
                            !value.is_finite() || !(0.0..=1.0).contains(&value)
                        }) {
                            return Err(EditorToolPanelContractError::new(
                                task.id.clone(),
                                "任务进度必须位于 0.0..=1.0",
                            ));
                        }
                        if task.state != EditorToolTaskState::Running && task.cancellable {
                            return Err(EditorToolPanelContractError::new(
                                task.id.clone(),
                                "只有运行中的任务可以取消",
                            ));
                        }
                    }
                }
            }
        }

        for target in diagnostic_targets {
            if !value_ids.contains(target.as_str()) {
                return Err(EditorToolPanelContractError::new(
                    target.to_string(),
                    "诊断目标不是已声明字段",
                ));
            }
        }

        let mut action_ids = HashSet::new();
        for action in &self.actions {
            valid_id(&action.id, "actions[].id")?;
            unique(&mut action_ids, action.id.as_str(), "actions[].id")?;
            non_empty(&action.label, "actions[].label")?;
        }
        Ok(())
    }
}

fn validate_field<'a>(
    field: &'a EditorToolField,
    ids: &mut HashSet<&'a str>,
) -> Result<(), EditorToolPanelContractError> {
    valid_id(&field.id, "fields[].id")?;
    unique(ids, field.id.as_str(), "fields[].id")?;
    non_empty(&field.label, "fields[].label")?;
    if field.required && field.value.is_none() {
        return Err(EditorToolPanelContractError::new(
            field.id.to_string(),
            "必填字段没有值",
        ));
    }
    if let Some(value) = &field.value {
        if !field.kind.accepts(value) {
            return Err(EditorToolPanelContractError::new(
                field.id.to_string(),
                "字段值类型与字段类型不匹配",
            ));
        }
        validate_field_value(field, value)?;
    }
    validate_field_kind(field)
}

fn validate_field_kind(field: &EditorToolField) -> Result<(), EditorToolPanelContractError> {
    match &field.kind {
        EditorToolFieldKind::Number(config) => {
            finite_option(config.minimum, &field.id)?;
            finite_option(config.maximum, &field.id)?;
            if config
                .minimum
                .zip(config.maximum)
                .is_some_and(|(min, max)| min > max)
            {
                return Err(EditorToolPanelContractError::new(
                    field.id.to_string(),
                    "数值字段最小值不能大于最大值",
                ));
            }
            if config
                .step
                .is_some_and(|step| !step.is_finite() || step <= 0.0)
            {
                return Err(EditorToolPanelContractError::new(
                    field.id.to_string(),
                    "数值字段步长必须是有限正数",
                ));
            }
        }
        EditorToolFieldKind::Enumeration(config) => {
            let mut values = HashSet::new();
            for option in &config.options {
                non_empty(&option.value, "enumeration.options[].value")?;
                non_empty(&option.label, "enumeration.options[].label")?;
                unique(
                    &mut values,
                    option.value.as_str(),
                    "enumeration.options[].value",
                )?;
            }
        }
        EditorToolFieldKind::Text(_) | EditorToolFieldKind::Boolean => {}
    }
    Ok(())
}

fn validate_field_value(
    field: &EditorToolField,
    value: &EditorToolValue,
) -> Result<(), EditorToolPanelContractError> {
    match (&field.kind, value) {
        (EditorToolFieldKind::Number(config), EditorToolValue::Number(number)) => {
            if !number.is_finite()
                || config.minimum.is_some_and(|minimum| *number < minimum)
                || config.maximum.is_some_and(|maximum| *number > maximum)
            {
                return Err(EditorToolPanelContractError::new(
                    field.id.to_string(),
                    "数值字段当前值无效或超出范围",
                ));
            }
        }
        (EditorToolFieldKind::Enumeration(config), EditorToolValue::Enumeration(selected))
            if !config
                .options
                .iter()
                .any(|option| option.value == *selected && option.enabled) =>
        {
            return Err(EditorToolPanelContractError::new(
                field.id.to_string(),
                "枚举字段当前值不是可用选项",
            ));
        }
        _ => {}
    }
    Ok(())
}

fn valid_id<T: AsRef<str>>(id: &T, path: &str) -> Result<(), EditorToolPanelContractError> {
    let value = id.as_ref();
    if value.trim().is_empty() || value.trim() != value {
        return Err(EditorToolPanelContractError::new(
            path,
            "稳定标识不能为空或带首尾空白",
        ));
    }
    Ok(())
}

fn non_empty(value: &str, path: &str) -> Result<(), EditorToolPanelContractError> {
    if value.trim().is_empty() {
        return Err(EditorToolPanelContractError::new(path, "文本不能为空"));
    }
    Ok(())
}

fn unique<'a>(
    values: &mut HashSet<&'a str>,
    value: &'a str,
    path: &str,
) -> Result<(), EditorToolPanelContractError> {
    if !values.insert(value) {
        return Err(EditorToolPanelContractError::new(path, "稳定标识重复"));
    }
    Ok(())
}

fn finite_option(
    value: Option<f64>,
    id: &EditorToolValueId,
) -> Result<(), EditorToolPanelContractError> {
    if value.is_some_and(|number| !number.is_finite()) {
        return Err(EditorToolPanelContractError::new(
            id.to_string(),
            "数值字段边界必须是有限数",
        ));
    }
    Ok(())
}

#[path = "validation/table.rs"]
mod table;
use table::validate_table;
