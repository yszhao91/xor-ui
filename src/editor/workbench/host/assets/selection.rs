//! 资源选择请求、明确结果与原作者事务的唯一适配；取消不赋值。
use super::*;
use xor_ui::{
    AssetPickerEntry, AssetPickerResult, AssetType, Component, EventCtx, PropertyGridValue, t,
};

impl EditorWorkbench {
    /// 打开类型限定的共用资源选择器；保留原引用，确认前不提交事务。
    pub fn open_asset_picker_request(&mut self, request: &AssetPickerRequest) -> bool {
        let snapshot = self.read_state(|state| {
            let inspector = state.selected_inspector();
            let document = inspector.session().document();
            let property = document.property(&request.component_id, &request.property_id)?;
            if document.scope != request.scope
                || document.selected_entity_ids != request.selected_entity_ids
                || property.read_only
                || property.value != PropertyGridValue::Asset(request.current.clone())
            {
                return None;
            }
            let entries: Vec<_> = state
                .assets
                .iter()
                .filter(|asset| asset.kind.inspector_type() == request.current.asset_type)
                .cloned()
                .map(|asset| {
                    let enabled = !matches!(
                        asset.status,
                        EditorAssetStatus::Failed(_) | EditorAssetStatus::Unsupported
                    );
                    AssetPickerEntry {
                        item: asset.into_ui_item(),
                        enabled,
                    }
                })
                .collect();
            // 空目录仍保留请求的类型，后台资源到达后不能退化为全类型弹窗。
            let kind = match request.current.asset_type.as_str() {
                "Texture" => AssetType::Image,
                "Mesh" => AssetType::Model,
                "Material" => AssetType::Material,
                "Prefab" => AssetType::Prefab,
                "Audio" => AssetType::Audio,
                "Script" => AssetType::Script,
                "Animation" => AssetType::Animation,
                "Scene" => AssetType::Scene,
                "Data" => AssetType::Data,
                _ => AssetType::All,
            };
            Some((
                state.asset_root_path.clone(),
                property.label.clone(),
                kind,
                entries,
                state.asset_catalog_revision,
            ))
        });
        let Some((root, label, kind, entries, revision)) = snapshot else {
            return false;
        };
        self.asset_picker_binding = Some((request.clone(), root, revision));
        let import_enabled = self.read_state(|s| {
            s.menu_item_states()
                .find(|m| m.command == "assets/import_asset")
                .is_some_and(|m| !m.disabled)
        });
        self.asset_picker.set_import_enabled(import_enabled);
        self.asset_picker.set_viewport(self.size.0, self.size.1);
        self.asset_picker.open(
            format!("{} · {}", t("asset.picker.title"), label),
            kind,
            entries,
            request.current.id.as_deref(),
        );
        self.asset_picker
            .update_transform(&self.transform.world_transform);
        true
    }

    pub(in crate::editor::workbench) fn reconcile_asset_picker(&mut self, ctx: &mut EventCtx) {
        let stale = self
            .asset_picker_binding
            .as_ref()
            .is_some_and(|(request, root, _)| {
                self.read_state(|state| {
                    let document = state.selected_inspector().session().document();
                    state.asset_root_path != *root
                        || document.scope != request.scope
                        || document.selected_entity_ids != request.selected_entity_ids
                })
            });
        if stale {
            self.asset_picker_binding = None;
            self.asset_picker.take_result();
            self.asset_picker.close(ctx);
            ctx.request_redraw();
            return;
        }

        if let Some(result) = self.asset_picker.take_result() {
            if result == AssetPickerResult::ImportRequested {
                self.asset_picker_binding = None;
                self.dispatch_host_command(
                    ctx,
                    super::super::super::EditorWorkbenchCommand::new("assets/import_asset"),
                );
                ctx.request_redraw();
                return;
            }
            if let Some((request, root, _)) = self.asset_picker_binding.take()
                && self.commit_asset_picker_result(&request, &root, result)
                && let Some(focus) =
                    self.read_state(|s| s.selected_inspector().property_grid().focus_registration())
            {
                ctx.request_focus(focus.id);
            }
            ctx.request_redraw();
        } else if !self.asset_picker.is_open() {
            self.asset_picker_binding = None;
        }
    }

    /// 后台缩略图到达时更新已打开弹窗；搜索、目录和选中项保持，不重开模态或赋值。
    pub(in crate::editor::workbench) fn refresh_asset_picker_catalog(&mut self) {
        if !self.asset_picker.is_open() {
            return;
        }
        let Some((request, root, revision)) = self.asset_picker_binding.as_ref() else {
            return;
        };
        let updated = self.read_state(|state| {
            if &state.asset_root_path != root || state.asset_catalog_revision == *revision {
                return None;
            }
            let entries = state
                .assets
                .iter()
                .filter(|asset| asset.kind.inspector_type() == request.current.asset_type)
                .cloned()
                .map(|asset| AssetPickerEntry {
                    enabled: !matches!(
                        asset.status,
                        EditorAssetStatus::Failed(_) | EditorAssetStatus::Unsupported
                    ),
                    item: asset.into_ui_item(),
                })
                .collect();
            Some((state.asset_catalog_revision, entries))
        });
        if let Some((revision, entries)) = updated {
            self.asset_picker.replace_entries(entries);
            if let Some(binding) = &mut self.asset_picker_binding {
                binding.2 = revision;
            }
        }
    }

    pub(in crate::editor::workbench) fn commit_asset_picker_result(
        &self,
        request: &AssetPickerRequest,
        root: &str,
        result: AssetPickerResult,
    ) -> bool {
        self.with_state(|state| {
            if state.asset_root_path != root {
                return false;
            }
            let document = state.selected_inspector().session().document();
            let Some(property) = document.property(&request.component_id, &request.property_id)
            else {
                return false;
            };
            // 模态期间切换对象、项目或撤销作者值，都使这个请求过期。
            if document.scope != request.scope
                || document.selected_entity_ids != request.selected_entity_ids
                || property.read_only
                || property.value != PropertyGridValue::Asset(request.current.clone())
            {
                return false;
            }
            let value = match result {
                AssetPickerResult::ImportRequested => return false,
                AssetPickerResult::Cleared => AssetReference::empty(&request.current.asset_type),
                AssetPickerResult::Selected(id) => {
                    let Some(asset) = state.assets.iter().find(|asset| {
                        asset.id == id
                            && asset.kind.inspector_type() == request.current.asset_type
                            && !matches!(
                                asset.status,
                                EditorAssetStatus::Failed(_) | EditorAssetStatus::Unsupported
                            )
                    }) else {
                        return false;
                    };
                    AssetReference::new(asset.kind.inspector_type(), &asset.id, &asset.name)
                }
            };
            let label = value.id.clone().unwrap_or_default();
            let changed = state.selected_inspector_mut().assign_asset(
                &request.component_id,
                &request.property_id,
                value,
            );
            if changed {
                state.selected_inspector_mut().take_changed();
                let command = format!(
                    "asset/{}/{}={label}",
                    request.component_id, request.property_id
                );
                state.mark_inspector_update(command.clone());
                state.record_console_command(format!(
                    "inspector:{}/{command}",
                    state.selected_entity_id
                ));
            }
            changed
        })
    }
}
