//! UI与文件共用的设置值编码；字段说明/选项来自原模型，未知插件值原样保留。
use super::*;
use crate::t;
use serde_json::{Map, Value};
mod jsonc;
impl EditorSettingsModel {
    /// 输出可人工编辑的键值配置；瞬态凭据和运行诊断不属于这个值文件。
    pub fn configuration_json(&self) -> String {
        let mut values: Map<String, Value> = self.extra_values.clone().into_iter().collect();
        values.insert(
            "$xor".into(),
            serde_json::json!({"version":1,"kind":self.kind,"revision":self.revision}),
        );
        for section in &self.sections {
            for field in &section.fields {
                if !field.read_only {
                    values.insert(
                        format!("{}.{}", section.key, field.key),
                        primitive(&field.value),
                    );
                }
            }
        }
        format!(
            "{}\n",
            serde_json::to_string_pretty(&values).expect("设置值可序列化")
        )
    }
    /// JSONC注释/尾逗号可用；只转换原schema已知的值，保留未知命名空间数据。
    pub fn with_configuration_json(&self, source: &str) -> Result<Self, String> {
        let source = jsonc::normalize(source)?;
        let mut values: Map<String, Value> = serde_json::from_str(&source)
            .map_err(|error| format!("{}: {error}", t("vscode.json_invalid")))?;
        // 完整旧模型解析失败不能降级为未知插件配置而静默吞掉损坏字段。
        if values.contains_key("sections")
            || values.contains_key("kind")
            || values.contains_key("revision")
        {
            return Err(t("vscode.json_legacy_shape"));
        }
        let mut model = self.clone();
        if let Some(meta) = values.remove("$xor") {
            if meta.get("version").and_then(Value::as_u64) != Some(1) {
                return Err(t("vscode.json_version"));
            }
            let kind: EditorSettingKind = serde_json::from_value(
                meta.get("kind")
                    .cloned()
                    .ok_or(t("vscode.json_scope_missing"))?,
            )
            .map_err(|e| e.to_string())?;
            if kind != model.kind {
                return Err(t("vscode.json_scope"));
            }
            model.revision = meta
                .get("revision")
                .and_then(Value::as_u64)
                .ok_or(t("vscode.json_revision"))?;
        }
        for section in &mut model.sections {
            for field in &mut section.fields {
                let key = format!("{}.{}", section.key, field.key);
                let value = match values.remove(&key) {
                    Some(value) => value,
                    None if field.read_only => continue,
                    // 删除覆盖项恢复schema默认值，与磁盘初载保持同一含义。
                    None => primitive(&field.default_value),
                };
                if field.read_only && value != primitive(&field.value) {
                    return Err(format!("{}: {key}", t("vscode.json_readonly")));
                }
                field.value = match &field.value {
                    EditorSettingValue::Bool(_) => value.as_bool().map(EditorSettingValue::Bool),
                    EditorSettingValue::Number(_) => value
                        .as_f64()
                        .filter(|x| x.is_finite())
                        .map(EditorSettingValue::Number),
                    EditorSettingValue::Text(_) => {
                        value.as_str().map(|s| EditorSettingValue::Text(s.into()))
                    }
                    EditorSettingValue::Choice { options, .. } => value
                        .as_str()
                        .filter(|s| options.iter().any(|o| o == *s))
                        .map(|s| EditorSettingValue::Choice {
                            selected: s.into(),
                            options: options.clone(),
                        }),
                }
                .ok_or_else(|| format!("{}: {key}", t("vscode.json_type")))?;
            }
        }
        model.extra_values = values.into_iter().collect();
        Ok(model)
    }
}
fn primitive(value: &EditorSettingValue) -> Value {
    match value {
        EditorSettingValue::Bool(v) => Value::Bool(*v),
        EditorSettingValue::Number(v) => serde_json::json!(v),
        EditorSettingValue::Text(v) => Value::String(v.clone()),
        EditorSettingValue::Choice { selected, .. } => Value::String(selected.clone()),
    }
}
#[cfg(test)]
mod tests;
