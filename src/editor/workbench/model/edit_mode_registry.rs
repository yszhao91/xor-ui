//! 编辑模式动态注册表与内置模式装配。

use crate::core::SemanticIcon;

use super::{SceneEditCapability, SceneEditModeDescriptor, SceneEditModeId, SceneViewMode};

/// 编辑模式注册表。重复 ID 会原位替换，保持工具栏顺序稳定。
#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct SceneEditModeRegistry {
    modes: Vec<SceneEditModeDescriptor>,
    revision: u64,
}

impl SceneEditModeRegistry {
    pub(in crate::editor::workbench) fn built_in() -> Self {
        let sketch_tools = [
            "line",
            "rectangle",
            "circle",
            "arc",
            "point",
            "construction",
            "fixed",
            "coincident",
            "horizontal",
            "vertical",
            "parallel",
            "perpendicular",
            "tangent",
            "equal",
            "concentric",
            "polyline",
            "solve",
        ];
        let feature_tools = [
            "extrude",
            "revolve",
            "boolean_union",
            "cut",
            "fillet",
            "chamfer",
            "array",
        ];
        let mut registry = Self {
            modes: Vec::new(),
            revision: 0,
        };
        registry.register(
            SceneEditModeDescriptor::new(SceneEditModeId::OBJECT, "对象", SemanticIcon::Pointer)
                .capabilities([SceneEditCapability::SELECT_OBJECT]),
        );
        registry.register(
            SceneEditModeDescriptor::new(SceneEditModeId::SKETCH, "草图", SemanticIcon::Edit)
                .view_mode(SceneViewMode::TwoD)
                .toolbar_keys(sketch_tools)
                .capabilities([
                    SceneEditCapability::WORKPLANE,
                    SceneEditCapability::SELECT_SKETCH,
                ]),
        );
        registry.register(
            SceneEditModeDescriptor::new(SceneEditModeId::FEATURE, "特征", SemanticIcon::Frame)
                .toolbar_keys(feature_tools)
                .capabilities([SceneEditCapability::SELECT_FEATURE]),
        );
        registry.register(
            SceneEditModeDescriptor::new(SceneEditModeId::ASSEMBLY, "装配", SemanticIcon::Move3D)
                .toolbar_keys(["reparent", "arrange"])
                .capabilities([SceneEditCapability::SELECT_OBJECT]),
        );
        registry
    }

    pub(in crate::editor::workbench) fn register(
        &mut self,
        descriptor: SceneEditModeDescriptor,
    ) -> bool {
        if descriptor.id().as_str().trim().is_empty() {
            return false;
        }
        if let Some(index) = self
            .modes
            .iter()
            .position(|mode| mode.id() == descriptor.id())
        {
            if self.modes[index] == descriptor {
                return false;
            }
            self.modes[index] = descriptor;
        } else {
            self.modes.push(descriptor);
        }
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub(in crate::editor::workbench) fn get(
        &self,
        id: &SceneEditModeId,
    ) -> Option<&SceneEditModeDescriptor> {
        self.modes.iter().find(|mode| mode.id() == id)
    }

    pub(in crate::editor::workbench) fn revision(&self) -> u64 {
        self.revision
    }
}
