//! 原文档查询、合并、修改和序列化验证；公开身份与版本不变。
use super::*;
impl InspectorDocument {
    pub fn new(selected_entity_ids: Vec<String>, components: Vec<InspectorComponent>) -> Self {
        Self {
            schema_version: INSPECTOR_SCHEMA_VERSION,
            scope: InspectorDocumentScope::Selection,
            selected_entity_ids,
            components,
        }
    }

    /// 工具身份由宿主签发；不改变或伪造实体选择。
    pub fn tool_scope(mut self, id: impl Into<String>, title: impl Into<String>) -> Self {
        self.scope = InspectorDocumentScope::Tool {
            id: id.into(),
            title: title.into(),
        };
        self
    }

    pub fn property(&self, component_id: &str, property_id: &str) -> Option<&InspectorProperty> {
        self.components
            .iter()
            .find(|component| component.id == component_id)
            .and_then(|component| {
                component
                    .properties
                    .iter()
                    .find(|property| property.id == property_id)
            })
    }

    pub fn property_mut(
        &mut self,
        component_id: &str,
        property_id: &str,
    ) -> Option<&mut InspectorProperty> {
        self.components
            .iter_mut()
            .find(|component| component.id == component_id)
            .and_then(|component| {
                component
                    .properties
                    .iter_mut()
                    .find(|property| property.id == property_id)
            })
    }

    pub fn set_value(
        &mut self,
        component_id: &str,
        property_id: &str,
        value: InspectorValue,
    ) -> bool {
        let Some(property) = self.property_mut(component_id, property_id) else {
            return false;
        };
        if property.read_only || property.value == value {
            return false;
        }
        property.value = value;
        true
    }

    pub fn reset_property(&mut self, component_id: &str, property_id: &str) -> bool {
        self.property_mut(component_id, property_id)
            .is_some_and(InspectorProperty::reset)
    }

    pub fn remove_component(&mut self, component_id: &str) -> bool {
        if !self.scope.is_selection() {
            return false;
        }
        let Some(index) = self
            .components
            .iter()
            .position(|component| component.id == component_id && component.removable)
        else {
            return false;
        };
        self.components.remove(index);
        true
    }

    pub fn add_component(&mut self, component: InspectorComponent) -> bool {
        if !self.scope.is_selection() {
            return false;
        }
        if self
            .components
            .iter()
            .any(|existing| existing.id == component.id)
        {
            return false;
        }
        self.components.push(component);
        true
    }

    pub fn set_component_expanded(&mut self, component_id: &str, expanded: bool) -> bool {
        let Some(component) = self
            .components
            .iter_mut()
            .find(|component| component.id == component_id)
        else {
            return false;
        };
        if component.expanded == expanded {
            return false;
        }
        component.expanded = expanded;
        true
    }

    pub fn move_component(&mut self, component_id: &str, offset: isize) -> bool {
        if !self.scope.is_selection() {
            return false;
        }
        let Some(index) = self
            .components
            .iter()
            .position(|component| component.id == component_id)
        else {
            return false;
        };
        let next = index.saturating_add_signed(offset);
        if next >= self.components.len() || next == index {
            return false;
        }
        self.components.swap(index, next);
        true
    }

    pub fn toggle_component(&mut self, component_id: &str) -> bool {
        let Some(component) = self
            .components
            .iter_mut()
            .find(|component| component.id == component_id)
        else {
            return false;
        };
        component.expanded = !component.expanded;
        true
    }

    pub fn matching_component_indices(&self, query: &str) -> Vec<usize> {
        let query = query.trim().to_lowercase();
        self.components
            .iter()
            .enumerate()
            .filter_map(|(index, component)| {
                let matches_component = query.is_empty()
                    || component.id.to_lowercase().contains(&query)
                    || component.title.to_lowercase().contains(&query);
                let matches_property = component.properties.iter().any(|property| {
                    property.id.to_lowercase().contains(&query)
                        || property.label.to_lowercase().contains(&query)
                });
                (matches_component || matches_property).then_some(index)
            })
            .collect()
    }

    /// 合并多个选中对象的共有组件和属性；不一致的值显示为 Mixed。
    pub fn merge_selection(documents: &[Self]) -> Option<Self> {
        let first = documents.first()?.clone();
        if documents.iter().any(|d| !d.scope.is_selection()) {
            return (documents.len() == 1 && first.validate().is_ok()).then_some(first);
        }
        let mut merged = first;
        merged.selected_entity_ids = documents
            .iter()
            .flat_map(|document| document.selected_entity_ids.iter().cloned())
            .collect();
        merged.components.retain_mut(|component| {
            let matching = documents
                .iter()
                .skip(1)
                .filter_map(|document| {
                    document
                        .components
                        .iter()
                        .find(|candidate| candidate.id == component.id)
                })
                .collect::<Vec<_>>();
            if matching.len() + 1 != documents.len() {
                return false;
            }
            component.properties.retain_mut(|property| {
                let values = matching
                    .iter()
                    .filter_map(|candidate| {
                        candidate
                            .properties
                            .iter()
                            .find(|item| item.id == property.id)
                    })
                    .collect::<Vec<_>>();
                if values.len() + 1 != documents.len() {
                    return false;
                }
                if values.iter().any(|item| item.value != property.value) {
                    property.value = InspectorValue::Mixed;
                }
                true
            });
            !component.properties.is_empty()
        });
        Some(merged)
    }

    pub fn to_json_pretty(&self) -> Result<String, InspectorSerializationError> {
        serde_json::to_string_pretty(self).map_err(InspectorSerializationError::Json)
    }

    pub fn from_json(source: &str) -> Result<Self, InspectorSerializationError> {
        let document: Self =
            serde_json::from_str(source).map_err(InspectorSerializationError::Json)?;
        document.validate()?;
        Ok(document)
    }

    pub(crate) fn validate(&self) -> Result<(), InspectorSerializationError> {
        if self.schema_version != INSPECTOR_SCHEMA_VERSION {
            return Err(InspectorSerializationError::UnsupportedVersion {
                expected: INSPECTOR_SCHEMA_VERSION,
                actual: self.schema_version,
            });
        }
        if !self.scope.valid() {
            return Err(InspectorSerializationError::InvalidScope);
        }
        let mut component_ids = HashSet::new();
        for component in &self.components {
            if !component_ids.insert(component.id.as_str()) {
                return Err(InspectorSerializationError::DuplicateComponent(
                    component.id.clone(),
                ));
            }
            let mut property_ids = HashSet::new();
            for property in &component.properties {
                if !property_ids.insert(property.id.as_str()) {
                    return Err(InspectorSerializationError::DuplicateProperty {
                        component: component.id.clone(),
                        property: property.id.clone(),
                    });
                }
            }
        }
        Ok(())
    }
}
