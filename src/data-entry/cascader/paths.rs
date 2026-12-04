//! paths：复用原类型和状态，保留原执行顺序。
use super::*;

impl Cascader {
    pub(super) fn column_paths(&self) -> Vec<Vec<usize>> {
        let mut paths = vec![Vec::new()];
        let mut prefix = Vec::new();
        for &index in &self.active_path {
            let Some(option) = self.option_at_path(&prefix, index) else {
                break;
            };
            if option.children.as_ref().is_none_or(Vec::is_empty) {
                break;
            }
            prefix.push(index);
            paths.push(prefix.clone());
        }
        paths
    }

    pub(super) fn options_at_path(&self, path: &[usize]) -> Option<&[CascaderOption]> {
        let mut options = self.config.options.as_slice();
        for &index in path {
            let option = options.get(index)?;
            options = option.children.as_deref()?;
        }
        Some(options)
    }

    pub(super) fn option_at_path(
        &self,
        parent_path: &[usize],
        index: usize,
    ) -> Option<&CascaderOption> {
        self.options_at_path(parent_path)
            .and_then(|options| options.get(index))
    }

    pub(super) fn option_path_for(&self, level: usize, index: usize) -> Vec<usize> {
        let mut path = self.column_paths().get(level).cloned().unwrap_or_default();
        path.push(index);
        path
    }

    pub(super) fn sync_active_path_from_selection(&mut self) {
        if self.selected_path.is_empty() {
            self.active_path.clear();
        } else {
            self.active_path = self
                .selected_path
                .iter()
                .copied()
                .take(self.selected_path.len().saturating_sub(1))
                .collect();
        }
    }

    pub(super) fn values_for_path(&self, path: &[usize]) -> Vec<String> {
        let mut result = Vec::new();
        let mut parent = Vec::new();
        for &index in path {
            let Some(option) = self.option_at_path(&parent, index) else {
                break;
            };
            result.push(option.value.clone());
            parent.push(index);
        }
        result
    }

    pub(super) fn labels_for_path(&self, path: &[usize]) -> Vec<String> {
        let mut result = Vec::new();
        let mut parent = Vec::new();
        for &index in path {
            let Some(option) = self.option_at_path(&parent, index) else {
                break;
            };
            result.push(option.label.clone());
            parent.push(index);
        }
        result
    }

    pub(super) fn is_path_prefix(candidate: &[usize], path: &[usize]) -> bool {
        candidate.len() <= path.len() && candidate.iter().zip(path.iter()).all(|(a, b)| a == b)
    }
}
