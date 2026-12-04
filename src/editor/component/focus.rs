//! 宿主定位属性时展开分组并滚到可见区域，领域参数名称由宿主提供。
use super::*;
use crate::InspectorEditorKind;

impl EditorInspector {
    /// 拖放只接收当前可见、可编辑的原资产字段；重复字段名由组件身份区分。
    pub(crate) fn asset_request_at_world_point(&self, point: Point) -> Option<AssetPickerRequest> {
        let (component_id, property_id, current, anchor) =
            self.grid.asset_target_at_world_point(point)?;
        Some(AssetPickerRequest {
            scope: self.session.document().scope.clone(),
            selected_entity_ids: self.session.document().selected_entity_ids.clone(),
            component_id,
            property_id,
            current,
            anchor,
        })
    }
    /// 查询原Select弹层真实命中范围；不把整个Inspector面板当作弹层。
    pub(crate) fn property_popup_contains_world_point(&self, point: Point) -> bool {
        self.search.text_context_menu_contains_world_point(point)
            || self.grid.property_popup_contains_world_point(point)
    }
    /// 弹层状态由原PropertyGrid/Select唯一持有，宿主只读取路由优先级。
    pub(crate) fn property_popup_is_open(&self) -> bool {
        self.search.text_context_menu_is_open() || self.grid.property_popup_is_open()
    }

    pub(crate) fn begin_property_edit(&mut self, property_key: &str, ctx: &mut EventCtx) -> bool {
        let Some((section, editor)) = self.grid.sections.iter().find_map(|section| {
            section
                .items
                .iter()
                .find(|item| item.key == property_key)
                .map(|item| (section.key.clone(), item.editor))
        }) else {
            return false;
        };
        // 显式定位可覆盖上次搜索和折叠，但不修改作者文档或撤销历史。
        self.set_query("");
        self.grid.set_section_expanded(&section, true);
        self.grid.reveal_property_group(property_key);
        if let Some(rect) = self.grid.property_field_rect(property_key) {
            let delta = if rect.y < 0.0 {
                rect.y
            } else {
                (rect.bottom() - self.grid.size.1).max(0.0)
            };
            self.grid
                .set_scroll_offset(self.grid.scroll_offset() + delta);
        }
        if matches!(
            editor,
            InspectorEditorKind::Text
                | InspectorEditorKind::Number
                | InspectorEditorKind::Vector
                | InspectorEditorKind::Color
        ) {
            self.grid.begin_edit_by_key(property_key, ctx)
        } else {
            // 选择、复选、资产和只读字段只定位；模拟激活会循环选项或隐式改值。
            ctx.request_redraw();
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requested_edit_reveals_hidden_field_without_changing_author_data() {
        let properties = (0..30)
            .map(|i| {
                crate::InspectorProperty::new(
                    format!("p{i}"),
                    format!("参数{i}"),
                    InspectorValue::Number(i as f64),
                    crate::InspectorEditorKind::Number,
                )
            })
            .collect();
        let document = InspectorDocument::new(
            vec!["object".into()],
            vec![InspectorComponent::new("parameters", "参数", properties)],
        );
        let mut inspector = EditorInspector::new(InspectorSession::new(document.clone()));
        inspector.set_size(320.0, 240.0);
        inspector.set_query("p0");
        inspector.grid.set_section_expanded("parameters", false);
        assert!(inspector.begin_property_edit("p29", &mut EventCtx::default()));
        let rect = inspector.grid.property_field_rect("p29").unwrap();
        assert!(rect.y >= 0.0 && rect.bottom() <= inspector.grid.size.1);
        assert!(inspector.scroll_offset() > 0.0);
        assert_eq!(inspector.session.document(), &document);
        assert!(!inspector.take_changed());
    }

    #[test]
    fn requested_select_and_checkbox_only_reveal_without_changing_values() {
        let document = InspectorDocument::new(
            vec!["environment".into()],
            vec![InspectorComponent::new(
                "environment",
                "环境",
                vec![
                    crate::InspectorProperty::new(
                        "mode",
                        "模式",
                        InspectorValue::Select {
                            selected: "Preview".into(),
                            options: vec!["Preview".into(), "Disabled".into()],
                        },
                        InspectorEditorKind::Select,
                    ),
                    crate::InspectorProperty::new(
                        "enabled",
                        "启用",
                        InspectorValue::Bool(true),
                        InspectorEditorKind::Checkbox,
                    ),
                ],
            )],
        );
        let mut inspector = EditorInspector::new(InspectorSession::new(document.clone()));
        for field in ["mode", "enabled"] {
            assert!(inspector.begin_property_edit(field, &mut EventCtx::default()));
            assert_eq!(
                inspector.grid.value(field),
                Some(&document.property("environment", field).unwrap().value)
            );
            assert_eq!(inspector.session.document(), &document);
            assert!(!inspector.take_changed());
        }
    }
}
