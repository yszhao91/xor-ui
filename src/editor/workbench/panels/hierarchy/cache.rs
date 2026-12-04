//! 层级树的跨帧结构、展开和选择缓存。

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use xor_ui::data_display::tree::{TreeModel, TreeView};

use super::super::super::state::EditorWorkbenchState;
use super::EditorEntity;
use super::search;

const MAX_WORKBENCH_CACHES: usize = 8;

thread_local! {
    static CACHES: RefCell<HashMap<usize, HierarchyCache>> = RefCell::new(HashMap::new());
}

#[derive(Clone)]
pub(super) struct HierarchySnapshot {
    pub(super) model: Arc<TreeModel>,
    pub(super) view: Arc<TreeView>,
    pub(super) expanded: Arc<HashSet<String>>,
    pub(super) selected: Arc<HashSet<String>>,
    pub(super) selected_order: Arc<[String]>,
}

pub(super) struct HierarchyInput<'a> {
    pub(super) entities: &'a [EditorEntity],
    pub(super) hierarchy_revision: u64,
    pub(super) expanded_ids: &'a [String],
    pub(super) selection_revision: u64,
    pub(super) selected_ids: &'a [String],
    pub(super) query: &'a str,
}

#[derive(Default)]
pub(super) struct HierarchyCache {
    hierarchy_revision: u64,
    entities_ptr: usize,
    entities_len: usize,
    expanded_ids: Vec<String>,
    selection_revision: u64,
    selected_ids: Vec<String>,
    model: Arc<TreeModel>,
    view: Arc<TreeView>,
    expanded: Arc<HashSet<String>>,
    selected: Arc<HashSet<String>>,
    selected_order: Arc<[String]>,
    rebuild_count: usize,
    query: String,
    language: Option<xor_ui::Language>,
    search_expanded: Vec<String>,
}

impl HierarchyCache {
    pub(super) fn update(&mut self, input: HierarchyInput<'_>) -> HierarchySnapshot {
        let entities_ptr = input.entities.as_ptr() as usize;
        let language = xor_ui::current_language();
        let query = input.query.trim();
        let structure_changed = self.rebuild_count == 0
            || self.query != query
            || self.language != Some(language)
            || self.hierarchy_revision != input.hierarchy_revision
            || self.entities_ptr != entities_ptr
            || self.entities_len != input.entities.len();
        if structure_changed {
            let (nodes, search_expanded) = search::filtered_nodes(input.entities, query);
            self.query = query.to_string();
            self.language = Some(language);
            self.search_expanded = search_expanded;
            self.model = Arc::new(TreeModel::from_nodes(&nodes));
            self.hierarchy_revision = input.hierarchy_revision;
            self.entities_ptr = entities_ptr;
            self.entities_len = input.entities.len();
            self.rebuild_count += 1;
        }

        let expansion_changed = structure_changed || self.expanded_ids != input.expanded_ids;
        if expansion_changed {
            self.expanded_ids = input.expanded_ids.to_vec();
            self.expanded = Arc::new(
                input
                    .expanded_ids
                    .iter()
                    .chain(self.search_expanded.iter())
                    .cloned()
                    .collect(),
            );
            self.view = Arc::new(TreeView::new(&self.model, &self.expanded));
        }

        if self.selection_revision != input.selection_revision
            || self.selected_ids != input.selected_ids
        {
            self.selection_revision = input.selection_revision;
            self.selected_ids = input.selected_ids.to_vec();
            self.selected = Arc::new(input.selected_ids.iter().cloned().collect());
            self.selected_order = Arc::from(input.selected_ids.to_vec());
        }

        HierarchySnapshot {
            model: Arc::clone(&self.model),
            view: Arc::clone(&self.view),
            expanded: Arc::clone(&self.expanded),
            selected: Arc::clone(&self.selected),
            selected_order: Arc::clone(&self.selected_order),
        }
    }

    #[cfg(test)]
    pub(super) fn rebuild_count(&self) -> usize {
        self.rebuild_count
    }
}

pub(super) fn snapshot_for_state(state: &EditorWorkbenchState) -> HierarchySnapshot {
    let key = state as *const EditorWorkbenchState as usize;
    CACHES.with(|caches| {
        let mut caches = caches.borrow_mut();
        if !caches.contains_key(&key) && caches.len() >= MAX_WORKBENCH_CACHES {
            caches.clear();
        }
        caches.entry(key).or_default().update(HierarchyInput {
            entities: &state.entities,
            hierarchy_revision: state.scene_hierarchy_revision,
            expanded_ids: &state.expanded_entity_ids,
            selection_revision: state.scene_selection_revision,
            selected_ids: &state.selected_entity_ids,
            query: state.hierarchy_search.value(),
        })
    })
}
