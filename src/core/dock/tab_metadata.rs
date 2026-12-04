//! 整批标签元数据只作用原Dock树；临时key计数不是持久索引或第二位置状态。
use super::*;
use std::collections::HashSet;

/// 原标签在一次已确认文件操作中的中立元数据变化；运行时实例始终保留。
#[derive(Debug, Clone)]
pub struct DockTabMetadataUpdate {
    pub source: String,
    pub target: String,
    pub label: String,
    pub icon: Option<String>,
}
fn collect_keys<'a>(node: &'a DockNode, keys: &mut HashMap<&'a str, usize>) {
    match node {
        DockNode::Panel { tabs, .. } => {
            for tab in tabs {
                *keys.entry(&tab.key).or_default() += 1;
            }
        }
        DockNode::Split { first, second, .. } => {
            collect_keys(first, keys);
            collect_keys(second, keys);
        }
    }
}
impl DockLayout {
    /// 整批一次检查真实key及目的占用；失败不取消交互、不修改树，也不解析内容别名。
    pub fn validate_tab_metadata_updates(
        &self,
        updates: &[DockTabMetadataUpdate],
    ) -> Result<(), String> {
        self.validated_metadata_update_count(updates).map(|_| ())
    }
    /// 同一次原树准入返回实际匹配数量；不另扫树或建立长期键缓存。
    fn validated_metadata_update_count(
        &self,
        updates: &[DockTabMetadataUpdate],
    ) -> Result<usize, String> {
        let mut keys = HashMap::new();
        if let Some(root) = self.root.as_ref().filter(|_| !updates.is_empty()) {
            collect_keys(root, &mut keys);
        }
        let (mut sources, mut targets) = (HashSet::new(), HashSet::new());
        let mut matched = 0;
        for update in updates {
            if update.source.is_empty()
                || update.target.is_empty()
                || !sources.insert(update.source.as_str())
                || !targets.insert(update.target.as_str())
            {
                return Err("标签键不能为空或在同批次重复".into());
            }
            let source_count = keys.get(update.source.as_str()).copied().unwrap_or(0);
            if source_count > 1
                || (update.source != update.target && keys.contains_key(update.target.as_str()))
            {
                return Err("目标标签已存在或原标签身份不唯一".into());
            }
            matched += source_count;
        }
        Ok(matched)
    }
    /// 全量准入后单次遍历原位提交；旧交互取消一次，几何重算一次，不激活后台页。
    pub fn apply_tab_metadata_updates(
        &mut self,
        updates: &[DockTabMetadataUpdate],
    ) -> Result<usize, String> {
        // 无真实源的空操作不得取消其它Tab原拖动、捕获或重新布局。
        if self.validated_metadata_update_count(updates)? == 0 {
            return Ok(0);
        }
        let updates = updates
            .iter()
            .map(|item| (item.source.as_str(), item))
            .collect::<HashMap<_, _>>();
        fn apply(node: &mut DockNode, updates: &HashMap<&str, &DockTabMetadataUpdate>) -> usize {
            match node {
                DockNode::Panel { tabs, .. } => {
                    let mut changed = 0;
                    for tab in tabs {
                        if let Some(update) = updates.get(tab.key.as_str()) {
                            tab.key.clone_from(&update.target);
                            tab.label.clone_from(&update.label);
                            tab.icon.clone_from(&update.icon);
                            changed += 1;
                        }
                    }
                    changed
                }
                DockNode::Split { first, second, .. } => {
                    apply(first, updates) + apply(second, updates)
                }
            }
        }
        // 复用原取消所有者；该入口只收状态，随后本批次统一重算几何。
        self.cancel_active_drag_state();
        let changed = self.root.as_mut().map_or(0, |root| apply(root, &updates));
        self.compute_layout();
        Ok(changed)
    }
}
