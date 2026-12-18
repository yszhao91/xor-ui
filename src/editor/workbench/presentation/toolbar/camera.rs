//! 命令选择左键手势，运行、相机计算和场景作者均由宿主保管。
use super::super::super::*;
use crate::SemanticIcon;
const TOOLS: [(&str, SemanticIcon, &str, &str, &str, &str); 3] = [
    (
        "camera/drag/orbit",
        SemanticIcon::OrbitCamera,
        "环绕",
        "Orbit",
        "左键环绕 · Alt + 左键",
        "Orbit · Alt + LMB",
    ),
    (
        "camera/drag/pan",
        SemanticIcon::Pan,
        "平移",
        "Pan",
        "左键平移 · 中键拖动",
        "Pan · MMB",
    ),
    (
        "camera/drag/dolly",
        SemanticIcon::ZoomIn,
        "推拉",
        "Dolly",
        "左键推拉 · 滚轮缩放",
        "Dolly · Wheel",
    ),
];
pub(super) fn mode(key: &str) -> Option<&'static str> {
    TOOLS.iter().find(|item| item.0 == key).map(|item| item.0)
}
pub(super) fn append(items: &mut Vec<ToolbarItem>, state: &EditorWorkbenchState, en: bool) {
    for (id, icon, zh, name, hint, help) in TOOLS {
        items.push(
            ToolbarItem::toggle(id, if en { name } else { zh }, 70.)
                .icon(icon)
                .active(state.camera_drag == Some(id))
                .tooltip(if en { help } else { hint }),
        );
    }
}
