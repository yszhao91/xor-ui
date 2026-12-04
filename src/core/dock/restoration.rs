//! 原Tab锚点只解析身份；容器资格交给目的原Panel。
use super::*;
impl DockLayout {
    pub fn attach_tab_to_first_panel(&mut self, tab: PanelTab) -> bool {
        fn first(node: &DockNode) -> &str {
            match node {
                DockNode::Panel { id, .. } => id,
                DockNode::Split { first: child, .. } => first(child),
            }
        }
        if let Some(id) = self.root.as_ref().map(|root| first(root).to_owned()) {
            self.attach_tab_to_panel(tab, &id, DockDirection::Center, None)
        } else {
            self.new_container_intent(DockDirection::Center)
                .is_some_and(|intent| match intent {
                    DockContainerIntent::Create(container) => {
                        self.attach_tab_at_edge(tab, DockDirection::Center, container)
                    }
                    DockContainerIntent::Existing(id) => {
                        self.attach_tab_to_panel(tab, &id, DockDirection::Center, None)
                    }
                })
        }
    }
    pub fn attach_tab_relative_to_key(
        &mut self,
        tab: PanelTab,
        key: &str,
        direction: DockDirection,
    ) -> bool {
        let Some((id, _)) = self.find_tab_location(key) else {
            return false;
        };
        self.attach_tab_to_panel(tab, &id, direction, None)
    }
    pub(super) fn find_tab_location(&self, tab_key: &str) -> Option<(String, usize)> {
        fn find(node: &DockNode, tab_key: &str) -> Option<(String, usize)> {
            match node {
                DockNode::Panel { id, tabs, .. } => tabs
                    .iter()
                    .position(|tab| tab.key == tab_key)
                    .map(|index| (id.clone(), index)),
                DockNode::Split { first, second, .. } => {
                    find(first, tab_key).or_else(|| find(second, tab_key))
                }
            }
        }
        let root = self.root.as_ref()?;
        // 精确文件身份优先；内容入口只作锚点，并优先沿用当前可见的同类标签。
        find(root, tab_key).or_else(|| {
            let tabs = self
                .get_active_tab_rects()
                .into_iter()
                .map(|(key, _)| key)
                .chain(self.all_tabs().into_iter().map(|tab| tab.key));
            tabs.filter(|key| (self.content_key_resolver)(key) == tab_key)
                .find_map(|key| find(root, &key))
        })
    }
}
