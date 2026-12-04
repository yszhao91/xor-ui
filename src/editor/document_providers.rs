//! 可扩展文件提供者集合，未知格式与多重匹配均明确报告。
use super::WorkbenchDocumentProvider;
use std::{collections::BTreeMap, path::Path, sync::Arc};
/// 注册表只持有提供者，不创建文档、窗口、历史或GPU。
#[derive(Default)]
pub struct WorkbenchDocumentProviders {
    entries: BTreeMap<&'static str, Arc<dyn WorkbenchDocumentProvider>>,
}
impl WorkbenchDocumentProviders {
    /// 重复或空身份拒绝注册，避免插件悄悄替换已安装编辑器。
    pub fn register(&mut self, provider: Arc<dyn WorkbenchDocumentProvider>) -> Result<(), String> {
        let id = provider.id();
        if id.trim().is_empty() || self.entries.contains_key(id) {
            return Err(format!("文件编辑器身份为空或重复：{id}"));
        }
        self.entries.insert(id, provider);
        Ok(())
    }
    /// 返回已装配提供者，用于发现和显式新建路由。
    pub fn iter(&self) -> impl Iterator<Item = &Arc<dyn WorkbenchDocumentProvider>> {
        self.entries.values()
    }
    /// 多个插件匹配同一文件时不依赖加载顺序猜测，要求调用者明确选择。
    pub fn select(
        &self,
        path: &Path,
    ) -> Result<Option<Arc<dyn WorkbenchDocumentProvider>>, String> {
        let mut matches = self.iter().filter(|provider| provider.supports(path));
        let selected = matches.next().cloned();
        if matches.next().is_some() {
            return Err(format!(
                "多个文件编辑器匹配{}，需要显式选择提供者",
                path.display()
            ));
        }
        Ok(selected)
    }
    /// 轻量路由探测，不读取文件内容或建立领域状态。
    pub fn supports(&self, path: &Path) -> bool {
        self.iter().any(|p| p.supports(path))
    }
    /// 已注册能力摘要；不把规划中的后缀伪装成已经实现的编辑器。
    pub fn metadata(&self) -> Vec<serde_json::Value> {
        self.iter()
            .map(|p| serde_json::json!({"id":p.id(),"extensions":p.file_extensions()}))
            .collect()
    }
}
