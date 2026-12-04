//! 无产品业务假设的默认区域菜单；创作菜单由宿主贡献。
use super::*;

impl EditorWorkbench {
    pub(super) fn context_items(&self, target: &WorkbenchContextTarget) -> Vec<ContextMenuItem> {
        let mut items = match target {
            WorkbenchContextTarget::RibbonGroup(_) => return Vec::new(),
            WorkbenchContextTarget::Hierarchy(_) => vec![
                ContextMenuItem::new("edit/rename", t("editor.rename"))
                    .icon(SemanticIcon::Edit)
                    .shortcut("F2"),
                ContextMenuItem::new("edit/duplicate", t("editor.duplicate"))
                    .icon(SemanticIcon::Copy)
                    .shortcut("Ctrl+D"),
                ContextMenuItem::separator(),
                ContextMenuItem::new("hierarchy/toggle_active", t("editor.toggle_active"))
                    .icon(SemanticIcon::Active),
                ContextMenuItem::new("hierarchy/toggle_hidden", t("editor.toggle_hidden"))
                    .icon(SemanticIcon::Visible),
                ContextMenuItem::new("hierarchy/toggle_locked", t("editor.toggle_locked"))
                    .icon(SemanticIcon::Locked),
                ContextMenuItem::new("hierarchy/create_folder", t("editor.create_folder"))
                    .icon(SemanticIcon::FolderPlus),
                ContextMenuItem::separator(),
                ContextMenuItem::new("edit/delete", t("common.delete"))
                    .icon(SemanticIcon::Delete)
                    .danger(true)
                    .shortcut("Delete"),
            ],
            WorkbenchContextTarget::Scene(_) => vec![
                ContextMenuItem::new("scene/focus_selection", t("editor.focus_selection"))
                    .icon(SemanticIcon::Frame)
                    .shortcut("F"),
                ContextMenuItem::new("scene/frame_all", t("editor.frame_all"))
                    .icon(SemanticIcon::Frame)
                    .shortcut("A"),
            ],
            WorkbenchContextTarget::Project(_) => {
                vec![
                    ContextMenuItem::new("assets/open", t("editor.open")).icon(SemanticIcon::Open),
                    ContextMenuItem::new("assets/reimport", t("editor.reimport"))
                        .icon(SemanticIcon::Reimport),
                    ContextMenuItem::new("assets/reveal", t("editor.reveal"))
                        .icon(SemanticIcon::Reveal),
                    ContextMenuItem::new("assets/duplicate", t("editor.duplicate"))
                        .icon(SemanticIcon::Copy),
                    ContextMenuItem::separator(),
                    ContextMenuItem::new("assets/delete", t("common.delete"))
                        .icon(SemanticIcon::Delete)
                        .danger(true),
                ]
            }
            WorkbenchContextTarget::Inspector(_) => vec![
                ContextMenuItem::new("edit/undo", t("editor.undo")),
                ContextMenuItem::new("edit/redo", t("editor.redo")),
            ],
            WorkbenchContextTarget::Panel(_) | WorkbenchContextTarget::Terminal(_) => vec![
                ContextMenuItem::new("window/float_panel", t("editor.float_window"))
                    .icon(SemanticIcon::FloatWindow),
                ContextMenuItem::new("window/close_panel", t("editor.close_panel"))
                    .icon(SemanticIcon::Close),
                ContextMenuItem::new("window/reset_layout", t("editor.reset_layout"))
                    .icon(SemanticIcon::Reset),
            ],
        };
        items.push(ContextMenuItem::separator());
        items.push(
            ContextMenuItem::new("ai/ask_context", t("editor.ai_ask"))
                .icon(SemanticIcon::Assistant),
        );
        items.push(
            ContextMenuItem::new("ai/explain_context", t("editor.ai_explain"))
                .icon(SemanticIcon::Assistant),
        );
        items.push(
            ContextMenuItem::new("ai/improve_context", t("editor.ai_improve"))
                .icon(SemanticIcon::Assistant),
        );
        items
    }
}
