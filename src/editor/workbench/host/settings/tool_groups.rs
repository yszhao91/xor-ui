//! 原编辑器设置中的工具组偏好；序列化值与控件投影共用同一类型。
use super::{EditorSettingKind, EditorSettingsModel};
use crate::{ToolGroupStyleChange, ToolbarGroupStyle};
use std::collections::BTreeMap;

const KEY: &str = "workbench.toolGroupStyles";

impl EditorSettingsModel {
    /// 缺少覆盖时沿工具贡献默认；未知插件组仍保留，不能冒充当前可用命令。
    pub fn tool_group_styles(&self) -> Result<BTreeMap<String, ToolbarGroupStyle>, String> {
        let Some(value) = self.extra_values.get(KEY) else {
            return Ok(BTreeMap::new());
        };
        if self.kind != EditorSettingKind::Editor {
            return Err("工具组样式属于编辑器设置".into());
        }
        let styles: BTreeMap<String, ToolbarGroupStyle> = serde_json::from_value(value.clone())
            .map_err(|error| format!("工具组样式配置无效：{error}"))?;
        for id in styles.keys() {
            validate_id(id)?;
        }
        Ok(styles)
    }

    /// 只构造给原 settings/apply 的候选；发布成功前不改变原控件或磁盘。
    pub fn with_tool_group_style(&self, change: &ToolGroupStyleChange) -> Result<Self, String> {
        if self.kind != EditorSettingKind::Editor {
            return Err("工具组样式属于编辑器设置".into());
        }
        validate_id(&change.group_id)?;
        let mut styles = self.tool_group_styles()?;
        styles.insert(change.group_id.clone(), change.style);
        let mut model = self.clone();
        model.revision = model.revision.checked_add(1).ok_or("设置修订已耗尽")?;
        model.extra_values.insert(
            KEY.into(),
            serde_json::to_value(styles).map_err(|error| error.to_string())?,
        );
        Ok(model)
    }
}

fn validate_id(id: &str) -> Result<(), String> {
    if id.trim().is_empty() || id.trim() != id || id.chars().any(char::is_control) {
        return Err("工具组配置必须使用有效的稳定标识".into());
    }
    Ok(())
}
