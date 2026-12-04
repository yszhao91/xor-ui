//! 原条目的稳定资源键投影；绘制仍复用原draw_icon_key和图集。
use super::*;

impl ToolbarItem {
    /// 贡献已内嵌的完整键，例如material:readme；不接入任意路径或在线SVG。
    /// 显式键优先于icon；未知键保持无有效图标，不能伪装成另一个动作。
    pub fn with_icon_key(mut self, key: impl Into<String>) -> Self {
        self.named_icon = Some(std::sync::Arc::new(key.into()));
        self
    }

    /// 原控件布局/纯图标准入/各绘制分支共用一个有效来源，不分配新资源表。
    pub fn icon_key(&self) -> Option<&str> {
        match self.named_icon.as_deref().map(String::as_str) {
            Some(key) => crate::icon_key_exists(key).then_some(key),
            None => self.icon.map(SemanticIcon::key),
        }
    }
}

#[cfg(test)]
#[path = "named_icons/tests.rs"]
mod tests;
