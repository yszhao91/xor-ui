//! 本窗口Tab转移采用原树候选；目标/来源失效时不提交半份布局。
use super::*;
impl DockLayout {
    pub(super) fn dock_panel(
        &mut self,
        source: &str,
        index: usize,
        target: &str,
        direction: DockDirection,
    ) {
        let direction = self.insertion_direction(target, direction);
        let edge = target == DOCK_ROOT_EDGE_TARGET && direction != DockDirection::Center;
        if source == target || (!edge && self.panel(target).is_none()) {
            return;
        }
        let intent = if edge {
            self.new_container_intent(direction)
        } else {
            None
        };
        if edge && intent.is_none() {
            return;
        }
        let Some(original) = self.root.as_ref() else {
            return;
        };
        let (remaining, tab) = Self::remove_tab_from_tree(original.clone(), source, index);
        let Some(tab) = tab else {
            return;
        };
        let root = if edge {
            match intent.expect("已校验根意图") {
                DockContainerIntent::Create(container) => Some(Self::wrap_root_with_tab_at_edge(
                    remaining, direction, tab, container,
                )),
                DockContainerIntent::Existing(id) => remaining.and_then(|mut root| {
                    Self::add_tab_to_panel(&mut root, &id, tab).then_some(root)
                }),
            }
        } else if let Some(mut root) = remaining {
            Self::split_panel_with_tab(&mut root, target, direction, tab, None).then_some(root)
        } else {
            None
        };
        if let Some(root) = root {
            self.root = Some(root);
            self.hidden_panels.remove(target);
            if self
                .maximized_panel
                .as_deref()
                .is_some_and(|id| id != target)
            {
                self.maximized_panel = None;
            }
            self.compute_layout();
        }
    }
}
