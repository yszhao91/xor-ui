//! 场景、选择与 Inspector 的宿主交换契约。

mod model;
mod patch;

use std::collections::HashSet;

use xor_ui::InspectorDocument;

use crate::editor::workbench::{EditorEntity, EditorWorkbench};

pub use model::{
    EditorHierarchyPatch, EditorInspectorDocumentsPatch, EditorSceneModel, EditorScenePatch,
    EditorSceneRevisions, EditorSelectionPatch,
};

/// Inspector 完成一次预览、提交、撤销或重做后交给宿主的更新。
#[derive(Debug, Clone)]
pub struct EditorInspectorUpdate {
    pub selected_entity_ids: Vec<String>,
    pub documents: Vec<InspectorDocument>,
    pub operation: Option<String>,
}

impl EditorWorkbench {
    /// 用宿主的真实场景快照替换内置参考实体。
    pub fn replace_scene_model(&self, model: EditorSceneModel) -> bool {
        self.with_state(|state| {
            let applied = patch::replace(state, model);
            if applied {
                state.scene_hierarchy_revision = state.scene_hierarchy_revision.saturating_add(1);
                state.scene_documents_revision = state.scene_documents_revision.saturating_add(1);
                state.scene_selection_revision = state.scene_selection_revision.saturating_add(1);
            }
            applied
        })
    }

    /// 按 revision 原子应用场景增量；未携带的数据域保持原状态。
    pub fn apply_scene_patch(&self, patch: EditorScenePatch) -> bool {
        if !patch::valid_patch_documents(&patch) {
            return false;
        }
        self.with_state(|state| {
            let mut changed = false;
            if patch.revisions.hierarchy > state.scene_hierarchy_revision
                && let Some(hierarchy) = patch.hierarchy
                && patch::apply_hierarchy(state, hierarchy)
            {
                state.scene_hierarchy_revision = patch.revisions.hierarchy;
                changed = true;
            }
            if patch.revisions.documents > state.scene_documents_revision
                && let Some(documents) = patch.inspector_documents
                && patch::apply_documents(state, documents)
            {
                state.scene_documents_revision = patch.revisions.documents;
                changed = true;
            }
            if patch.revisions.selection > state.scene_selection_revision
                && let Some(selection) = patch.selection
                && patch::apply_selection(state, selection)
            {
                state.scene_selection_revision = patch.revisions.selection;
                changed = true;
            }
            changed
        })
    }

    /// 返回工作台已经接受的分域 revision，供宿主诊断和测试。
    pub fn scene_revisions(&self) -> EditorSceneRevisions {
        self.read_state(|state| EditorSceneRevisions {
            hierarchy: state.scene_hierarchy_revision,
            documents: state.scene_documents_revision,
            selection: state.scene_selection_revision,
        })
    }

    pub fn selected_entity_id(&self) -> String {
        self.read_state(|state| state.selected_entity_id.clone())
    }

    /// 返回按场景顺序排列且主选项位于末尾的完整选区。
    pub fn selected_entity_ids(&self) -> Vec<String> {
        self.read_state(|state| state.selected_entity_ids.clone())
    }

    /// 更新实体名称、层级和展示元数据，同时保留 Inspector 历史与焦点。
    pub fn update_entities(&self, entities: Vec<EditorEntity>) -> bool {
        if entities.is_empty() {
            return false;
        }
        self.with_state(|state| {
            let known = state.entity_inspectors.keys().collect::<HashSet<_>>();
            if entities.iter().any(|entity| !known.contains(&entity.id)) {
                return false;
            }
            state.entities = entities;
            true
        })
    }

    pub fn set_selected_entity_id(&self, entity_id: &str) -> bool {
        self.with_state(|state| {
            let previous = state.selected_entity_id.clone();
            state.select_entity(entity_id);
            state.selected_entity_id != previous
        })
    }

    pub fn set_selected_entity_ids(
        &self,
        entity_ids: impl IntoIterator<Item = impl Into<String>>,
        primary_id: &str,
    ) -> bool {
        self.with_state(|state| {
            let previous = state.selected_entity_ids.clone();
            state.select_entities(
                entity_ids.into_iter().map(Into::into).collect::<Vec<_>>(),
                primary_id,
            );
            state.selected_entity_ids != previous
        })
    }

    /// 刷新真实场景快照，同时保留 Inspector 历史、搜索、滚动与焦点。
    pub fn synchronize_scene_model(&self, model: EditorSceneModel) -> bool {
        if model.entities.is_empty() {
            return self.replace_scene_model(model);
        }
        let Some(prepared) = patch::prepare_documents(model.inspector_documents) else {
            return false;
        };
        if model.entities.is_empty() && prepared.tool.is_none() {
            return false;
        }
        let entity_ids = model
            .entities
            .iter()
            .map(|entity| entity.id.clone())
            .collect::<HashSet<_>>();
        if entity_ids.len() != model.entities.len() {
            return false;
        }
        let documents = prepared.entities;

        self.with_state(|state| {
            if entity_ids
                .iter()
                .any(|entity_id| !state.entity_inspectors.contains_key(entity_id))
            {
                return false;
            }
            for entity_id in &entity_ids {
                let Some(document) = documents.get(entity_id).cloned() else {
                    continue;
                };
                let Some(inspector) = state.entity_inspectors.get_mut(entity_id) else {
                    continue;
                };
                inspector.synchronize_documents(vec![document]);
            }
            let selected_ids = model
                .selected_entity_ids
                .into_iter()
                .filter(|entity_id| entity_ids.contains(entity_id))
                .collect::<Vec<_>>();
            if selected_ids.len() > 1 {
                let selected_documents = selected_ids
                    .iter()
                    .filter_map(|entity_id| documents.get(entity_id).cloned())
                    .collect::<Vec<_>>();
                if let Some(primary) = selected_ids.last()
                    && let Some(inspector) = state.entity_inspectors.get_mut(primary)
                {
                    inspector.synchronize_documents(selected_documents);
                }
            }
            state.entities = model.entities;
            if let Some(primary) = selected_ids.last() {
                state.select_entities(selected_ids.clone(), primary);
            } else {
                state.select_entities(Vec::new(), "");
            }
            state.inspector_update_pending = false;
            state.inspector_operation = None;
            state.mount_tool_inspector(prepared.tool);
            true
        })
    }

    /// 同步宿主场景名称和未保存状态，仅在值发生变化时请求刷新。
    pub fn set_scene_status(&self, name: impl Into<String>, modified: bool) -> bool {
        let name = name.into();
        self.with_state(|state| {
            if state.scene_name == name && state.scene_modified == modified {
                return false;
            }
            state.scene_name = name;
            state.scene_modified = modified;
            true
        })
    }

    /// 设置宿主领域提供的通用状态栏指标；UI 不解释指标语义。
    pub fn set_host_status_metrics(&self, metrics: Vec<(String, String, String)>) -> bool {
        self.with_state(|state| {
            if state.host_status_metrics == metrics {
                return false;
            }
            state.host_status_metrics = metrics;
            true
        })
    }

    /// 请求当前 Inspector 中指定属性进入内联编辑态。
    pub fn request_inspector_property_edit(&self, property_key: impl Into<String>) -> bool {
        let property_key = property_key.into();
        self.with_state(|state| {
            if state.inspector_edit_request.as_deref() == Some(property_key.as_str()) {
                return false;
            }
            state.inspector_edit_request = Some(property_key);
            true
        })
    }

    /// 显式文档选择不能提交或丢失当前Inspector输入；查询不消费任何状态。
    pub fn document_selection_input_pending(&self) -> bool {
        self.read_state(|state| {
            state.inspector_update_pending || state.selected_inspector().has_pending_author_input()
        })
    }

    /// 取出一次 Inspector 事务更新；稳定帧不会重复产生数据。
    pub fn take_inspector_update(&self) -> Option<EditorInspectorUpdate> {
        self.with_state(|state| {
            // 事件冒泡负责低延迟通知，但宿主事务不能只依赖某一种停靠布局的
            // 冒泡路径。直接编辑 PropertyGrid 后，Inspector 自身的 changed
            // 标记才是权威提交信号；这里轮询一次可保证原生窗口、浮动面板和
            // 自动化输入都不会出现“控件已变，领域模型未提交”的假更新。
            if !state.inspector_update_pending {
                let entity_id = state.selected_entity_id.clone();
                let (changed, command) = {
                    let inspector = state.selected_inspector_mut();
                    let changed = inspector.take_changed();
                    let command = changed.then(|| {
                        inspector
                            .take_last_command()
                            .unwrap_or_else(|| "property_update".to_string())
                    });
                    (changed, command)
                };
                if changed {
                    let command = command.expect("changed Inspector 必须生成事务命令");
                    state.mark_inspector_update(command.clone());
                    state.record_console_command(format!("inspector:{entity_id}/{command}"));
                }
            }
            if !std::mem::take(&mut state.inspector_update_pending) {
                return None;
            }
            let operation = state.inspector_operation.take();
            let selected = state.selected_entity_ids.clone();
            let tool = state.tool_inspector.is_some();
            let inspector = state.selected_inspector();
            Some(EditorInspectorUpdate {
                selected_entity_ids: if tool {
                    selected
                } else {
                    inspector.session().document().selected_entity_ids.clone()
                },
                documents: inspector.session().selection_documents().to_vec(),
                operation,
            })
        })
    }
}
