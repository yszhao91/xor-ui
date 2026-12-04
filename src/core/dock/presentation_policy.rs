//! 外部导航替代功能区横向页签时，标题与命中仍使用原 Dock 标签身份。
use super::*;
/// 仅决定同一原标签的呈现，不改变文档身份或停靠树。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockTabPresentation {
    Document,
    Panel,
    TitleOnly,
}
pub(super) type DockTabPresentationPolicy =
    Arc<dyn Fn(DockPanelRef<'_>) -> DockTabPresentation + Send + Sync>;
impl DockLayout {
    /// 更新标题而不移动标签或改变持久化身份、活动页和停靠比例。
    pub fn set_tab_label(&mut self, key: &str, label: &str) -> bool {
        fn update(node: &mut DockNode, key: &str, label: &str) -> bool {
            match node {
                DockNode::Panel { tabs, .. } => tabs
                    .iter_mut()
                    .find(|tab| tab.key == key)
                    .is_some_and(|tab| {
                        if tab.label == label {
                            false
                        } else {
                            tab.label = label.to_owned();
                            true
                        }
                    }),
                DockNode::Split { first, second, .. } => {
                    update(first, key, label) || update(second, key, label)
                }
            }
        }
        self.root
            .as_mut()
            .is_some_and(|root| update(root, key, label))
    }
    /// 宿主决定哪些标签组仅显示活动标题；策略不序列化、不修改标签或文档。
    pub fn with_tab_title_policy(
        mut self,
        policy: impl Fn(&[PanelTab]) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.tab_presentation_policy = Some(Arc::new(move |panel| {
            if policy(panel.tabs) {
                DockTabPresentation::TitleOnly
            } else {
                DockTabPresentation::Document
            }
        }));
        self
    }
    /// 宿主根据原树的位置语义选择标签样式；不维护第二份停靠位置。
    pub fn with_tab_presentation_policy(
        mut self,
        policy: impl Fn(DockPanelRef<'_>) -> DockTabPresentation + Send + Sync + 'static,
    ) -> Self {
        self.tab_presentation_policy = Some(Arc::new(policy));
        self
    }
    pub(super) fn tab_presentation(&self, panel: DockPanelRef<'_>) -> DockTabPresentation {
        self.tab_presentation_policy
            .as_ref()
            .map_or(DockTabPresentation::Document, |policy| policy(panel))
    }
    pub(super) fn title_only(&self, panel: DockPanelRef<'_>) -> bool {
        self.tab_presentation(panel) == DockTabPresentation::TitleOnly
    }
    pub(super) fn panel_tab_layouts(
        &self,
        panel: DockPanelRef<'_>,
        rect: Rect,
    ) -> Vec<DockTabLayout> {
        let tabs = panel.tabs;
        let active = panel.active_tab;
        match self.tab_presentation(panel) {
            DockTabPresentation::Document => {
                return Self::tab_layouts(
                    tabs,
                    Rect::new(
                        rect.x,
                        rect.y,
                        (rect.width - self.header_reserved_width(panel)).max(0.0),
                        rect.height,
                    ),
                    panel.container.empty != DockEmptyBehavior::Remove,
                );
            }
            DockTabPresentation::Panel => {
                return Self::view_tab_layouts(tabs, rect, self.header_reserved_width(panel));
            }
            DockTabPresentation::TitleOnly => {}
        }
        if active >= tabs.len() || rect.width <= 0.0 {
            return Vec::new();
        }
        vec![DockTabLayout {
            index: active,
            tab_rect: Rect::new(
                rect.x + 4.0,
                rect.y,
                (rect.width - 8.0 - self.header_reserved_width(panel)).max(0.0),
                DOCK_TAB_BAR_HEIGHT,
            ),
            close_rect: None,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_only_geometry_and_hit_keep_active_original_index() {
        let tabs = vec![
            PanelTab::new("objects", "对象"),
            PanelTab::new("tools", "工具"),
        ];
        let mut dock = DockLayout::new(Rect::new(0.0, 0.0, 320.0, 600.0))
            .with_root(DockNode::Panel {
                id: "side".into(),
                container: DockContainerMetadata::default(),
                tabs: tabs.clone(),
                active_tab: 1,
            })
            .with_tab_title_policy(|_| true);
        dock.layout();
        let layouts = dock.panel_tab_layouts(
            dock.panel("side").unwrap(),
            Rect::new(0.0, 0.0, 320.0, 600.0),
        );
        assert_eq!(layouts.len(), 1);
        assert_eq!(layouts[0].index, 1);
        dock.handle_event(
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(Point::new(12.0, 12.0)),
        );
        assert!(matches!(
            dock.root,
            Some(DockNode::Panel { active_tab: 1, .. })
        ));
        assert_eq!(dock.all_tabs().len(), 2);
    }
}
