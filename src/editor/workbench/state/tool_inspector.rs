//! 工具Inspector的唯一挂载/清理；仍使用原EditorInspector与原输入树。
use super::*;
impl EditorWorkbenchState {
    pub(in crate::editor::workbench) fn has_inspector_content(&self) -> bool {
        self.tool_inspector.is_some() || !self.selected_entity_ids.is_empty()
    }
    pub(in crate::editor::workbench) fn inspector_component_action_enabled(&self) -> bool {
        self.inspector_component_insertion_enabled && self.tool_inspector.is_none()
    }
    pub(in crate::editor::workbench) fn clear_tool_inspector(&mut self) {
        // 没有Tool时不得消费宿主为即将发布的普通Inspector排队的定位请求。
        if self.tool_inspector.take().is_some() {
            self.clear_inspector_input();
        }
    }
    pub(in crate::editor::workbench) fn clear_inspector_input(&mut self) {
        self.inspector_update_pending = false;
        self.inspector_operation = None;
        self.inspector_edit_request = None;
    }
    pub(in crate::editor::workbench) fn mount_tool_inspector(
        &mut self,
        document: Option<InspectorDocument>,
    ) {
        let Some(document) = document else {
            self.clear_tool_inspector();
            return;
        };
        if let Some(current) = &mut self.tool_inspector
            && current.session().document().scope == document.scope
            && same_structure(current.session().document(), &document)
        {
            current.synchronize_documents(vec![document]);
            return;
        }
        // 旧选择Inspector仍在缓存；先让其隐藏输入退休，不能复活旧未提交文本。
        if self.tool_inspector.is_none() {
            self.selected_inspector_mut().discard_pending_author_input();
        }
        self.clear_inspector_input();
        self.tool_inspector = Some(EditorInspector::new(InspectorSession::new(document)));
    }
}
fn same_structure(left: &InspectorDocument, right: &InspectorDocument) -> bool {
    left.schema_version == right.schema_version
        && left.selected_entity_ids == right.selected_entity_ids
        && left.components.len() == right.components.len()
        && left.components.iter().zip(&right.components).all(|(a, b)| {
            a.id == b.id
                && a.properties.len() == b.properties.len()
                && a.properties
                    .iter()
                    .zip(&b.properties)
                    .all(|(x, y)| x.id == y.id && x.editor == y.editor)
        })
}
