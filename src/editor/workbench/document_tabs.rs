//! 原作者摘要到唯一Dock文件栏的投影，不持有文件内容、历史或第二活动作者。
use super::*;
mod events;
#[cfg(test)]
mod tests;

pub(super) const PREFIX: &str = "document:";
pub(super) fn content_key(key: &str) -> &str {
    if key.starts_with(PREFIX) {
        "scene"
    } else {
        key
    }
}

impl EditorWorkbench {
    /// 原Dock中的可见文件/视图身份；与共享内容入口分别用于宿主验收和焦点恢复。
    pub fn visible_tab_keys(&self) -> Vec<String> {
        self.dock_layout
            .get_active_tab_rects()
            .into_iter()
            .map(|(key, _)| key)
            .take(256)
            .collect()
    }
    pub(super) fn synchronize_document_tabs(&mut self) {
        let mut model = self.read_state(|s| s.scene_documents.clone());
        // 纯UI宿主的引导工作面不是文件；真实未保存文档仍有作者分配的独立ID。
        model
            .documents
            .retain(|d| !(d.path.is_empty() && d.id == self.profile.bootstrap.document_id));
        let previous = self.all_panels();
        let active = self.dock_layout.get_active_tab_rects();
        let mut activate = active.iter().any(|(key, _)| key == "scene");
        let active_key = format!("{PREFIX}{}", model.active_id);
        activate |= active
            .iter()
            .any(|(key, _)| key.starts_with(PREFIX) && key != &active_key);
        let light = crate::current_theme().colors.text_primary[0] < 0.5;
        let mut changed = false;
        for document in &model.documents {
            let key = format!("{PREFIX}{}", document.id);
            if self.sidebar_detached_keys.contains(&key)
                || (self.mode == WorkbenchMode::Detached
                    && !previous.iter().any(|tab| tab.key == key))
            {
                continue;
            }
            let name = document
                .path
                .rsplit(['/', '\\'])
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or(&document.title);
            let label = format!("{name}{}", if document.modified { " ●" } else { "" });
            let icon = if document.path.is_empty() {
                crate::SemanticIcon::Scene.key().into()
            } else {
                crate::file_icon_key(&document.path, false, false, light)
            };
            if !previous.iter().any(|tab| tab.key == key) {
                let mut tab = DockPanelTab::new(&key, &label).with_icon(&icon);
                tab.closable = true;
                changed |= self.attach_in_region(tab, workspace::view_regions::ViewRegion::Editor);
            }
            fn update(node: &mut DockNode, key: &str, label: &str, icon: &str) {
                match node {
                    DockNode::Panel { tabs, .. } => {
                        if let Some(tab) = tabs.iter_mut().find(|tab| tab.key == key) {
                            tab.label = label.into();
                            tab.icon = Some(icon.into());
                        }
                    }
                    DockNode::Split { first, second, .. } => {
                        update(first, key, label, icon);
                        update(second, key, label, icon);
                    }
                }
            }
            if let Some(root) = self.dock_layout.root.as_mut() {
                update(root, &key, &label, &icon);
            }
        }
        // 先挂真实文件再移除空编辑面板，避免最后一个锚点消失后误挂到左侧工具组。
        if self.mode == WorkbenchMode::Main
            && !model.documents.is_empty()
            && previous.iter().any(|tab| tab.key == "scene")
        {
            changed |= self.dock_layout.take_tab_by_key("scene").is_some();
        }
        if self.mode == WorkbenchMode::Main
            && model.documents.is_empty()
            && !previous.iter().any(|tab| tab.key == "scene")
            && !self.sidebar_detached_keys.contains("scene")
        {
            let tab = Self::dock_panel_tab("scene", &t("editor.project.overview"), "");
            changed |= self.attach_in_region(tab, workspace::view_regions::ViewRegion::Editor);
        }
        for tab in previous.iter().filter(|tab| tab.key.starts_with(PREFIX)) {
            if !model
                .documents
                .iter()
                .any(|d| tab.key == format!("{PREFIX}{}", d.id))
            {
                changed |= self.dock_layout.take_tab_by_key(&tab.key).is_some();
            }
        }
        if activate && !model.active_id.is_empty() {
            changed |= self.dock_layout.activate_tab_by_key(&active_key);
        } else {
            // 首次投影后台文件不能抢走正在编辑的文本/Chat或游戏视图。
            for (key, _) in active {
                self.dock_layout.activate_tab_by_key(&key);
            }
        }
        if changed {
            self.dock_layout.layout();
        }
    }
}
