//! 工具面板跨帧会话状态。

use std::collections::{BTreeMap, HashSet};

use xor_ui::{Input, InputConfig};
mod actions;
mod lifecycle;
mod scm_actions;
mod scroll;
pub(in crate::editor::workbench) use scm_actions::ScmActionControls;
pub(in crate::editor::workbench) use scroll::ToolPanelScrollDrag;

use crate::editor::workbench::host::{
    EditorToolField, EditorToolFieldKind, EditorToolPanelItem, EditorToolPanelModel,
    EditorToolRowId, EditorToolTable, EditorToolTableId, EditorToolTableSelectionMode,
    EditorToolTableSelectionRequest, EditorToolValue, EditorToolValueChangeRequest,
    EditorToolValueId,
};

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct EditorToolPanelSession {
    pub(in crate::editor::workbench) model: EditorToolPanelModel,
    pub(in crate::editor::workbench) inputs: BTreeMap<EditorToolValueId, Input>,
    pub(in crate::editor::workbench) invalid_numbers: HashSet<EditorToolValueId>,
    pub(in crate::editor::workbench) scroll_y: f32,
    pub(in crate::editor::workbench) scroll_drag: Option<scroll::ToolPanelScrollDrag>,
    pub(in crate::editor::workbench) hover_point: Option<crate::Point>,
    pub(in crate::editor::workbench) scm_actions: ScmActionControls,
}

impl EditorToolPanelSession {
    pub(in crate::editor::workbench) fn new(model: EditorToolPanelModel) -> Self {
        Self::with_controls(model, ScmActionControls::default())
    }

    fn with_controls(model: EditorToolPanelModel, scm_actions: ScmActionControls) -> Self {
        let mut session = Self {
            model,
            inputs: BTreeMap::new(),
            invalid_numbers: HashSet::new(),
            scroll_y: 0.0,
            scroll_drag: None,
            hover_point: None,
            scm_actions,
        };
        session.synchronize_inputs(true);
        if session.model.presentation == crate::EditorToolPanelPresentation::SourceControl {
            session.scm_actions.reconcile_items(&session.model);
        }
        session
    }

    pub(in crate::editor::workbench) fn reconcile(&mut self, model: EditorToolPanelModel) {
        if self.model.revision != model.revision {
            // 作者模型重置可替换Input，但同SCM原控件仍须保旧释放尾资格。
            let preserve_actions = self.model.presentation
                == crate::EditorToolPanelPresentation::SourceControl
                && model.presentation == crate::EditorToolPanelPresentation::SourceControl;
            let scm_actions = preserve_actions.then(|| std::mem::take(&mut self.scm_actions));
            *self = Self::with_controls(model, scm_actions.unwrap_or_default());
            return;
        }
        let values = self.model.current_values();
        let selections = self.model.current_table_selections();
        let collapsed = self
            .model
            .sections
            .iter()
            .map(|section| (section.id.clone(), section.collapsed))
            .collect::<BTreeMap<_, _>>();
        self.model = model;
        for section in &mut self.model.sections {
            if section.collapsible
                && let Some(value) = collapsed.get(&section.id)
            {
                section.collapsed = *value;
            }
        }
        for (id, value) in values {
            if let Some(field) = self.field_mut(&id)
                && field.kind.accepts(&value)
            {
                field.value = Some(value);
            }
        }
        for (id, rows) in selections {
            if let Some(table) = self.table_mut(&id) {
                table.selection.selected_rows = rows;
            }
        }
        self.synchronize_inputs(false);
        if self.model.presentation == crate::EditorToolPanelPresentation::SourceControl {
            self.scm_actions.reconcile_items(&self.model);
        }
    }

    fn synchronize_inputs(&mut self, reset: bool) {
        let fields = self
            .model
            .sections
            .iter()
            .flat_map(|section| section.items.iter())
            .filter_map(|item| match item {
                EditorToolPanelItem::Field(field)
                    if matches!(
                        &field.kind,
                        EditorToolFieldKind::Text(_) | EditorToolFieldKind::Number(_)
                    ) =>
                {
                    Some((
                        field.id.clone(),
                        field.kind.clone(),
                        field.value.clone(),
                        field.enabled,
                    ))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let known = fields
            .iter()
            .map(|(id, _, _, _)| id)
            .collect::<HashSet<_>>();
        self.inputs.retain(|id, _| known.contains(id));
        for (id, kind, value, enabled) in fields {
            let input = self
                .inputs
                .entry(id)
                .or_insert_with(|| Input::new(InputConfig::new()));
            input.config.disabled = !enabled;
            input.config.input_type = match &kind {
                EditorToolFieldKind::Text(text) if text.password => crate::InputType::Password,
                EditorToolFieldKind::Text(text) if text.multiline => crate::InputType::Textarea,
                _ => crate::InputType::Text,
            };
            input.config.placeholder = match &kind {
                EditorToolFieldKind::Text(text) => text.placeholder.clone(),
                _ => String::new(),
            };
            if reset || input.value().is_empty() {
                input.set_value(display_value(&kind, value.as_ref()));
            }
        }
    }

    fn field(&self, id: &EditorToolValueId) -> Option<&EditorToolField> {
        self.model
            .sections
            .iter()
            .flat_map(|section| &section.items)
            .find_map(|item| {
                matches!(item, EditorToolPanelItem::Field(field) if field.id == *id).then(|| {
                    match item {
                        EditorToolPanelItem::Field(field) => field,
                        _ => unreachable!(),
                    }
                })
            })
    }

    fn field_mut(&mut self, id: &EditorToolValueId) -> Option<&mut EditorToolField> {
        self.model
            .sections
            .iter_mut()
            .flat_map(|section| &mut section.items)
            .find_map(|item| match item {
                EditorToolPanelItem::Field(field) if field.id == *id => Some(field),
                _ => None,
            })
    }

    fn table_mut(&mut self, id: &EditorToolTableId) -> Option<&mut EditorToolTable> {
        self.model
            .sections
            .iter_mut()
            .flat_map(|section| &mut section.items)
            .find_map(|item| match item {
                EditorToolPanelItem::Table(table) if table.id == *id => Some(table),
                _ => None,
            })
    }
}

fn display_value(kind: &EditorToolFieldKind, value: Option<&EditorToolValue>) -> String {
    match (kind, value) {
        (_, None) => String::new(),
        (EditorToolFieldKind::Text(_), Some(EditorToolValue::Text(value))) => value.clone(),
        (EditorToolFieldKind::Number(config), Some(EditorToolValue::Number(value))) => {
            format!("{value:.precision$}", precision = config.precision as usize)
        }
        _ => String::new(),
    }
}
