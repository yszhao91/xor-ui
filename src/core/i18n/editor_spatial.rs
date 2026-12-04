//! 大场景空间维护的作者入口文案。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("editor.spatial_maintenance", "动态空间结构维护", "Dynamic spatial maintenance"),
        ("editor.spatial_work_items", "每帧重整工作项上限", "Rebuild work items per frame"),
        ("editor.spatial_changed_sources", "触发重整的变更数量", "Changed sources before rebuild"),
        ("editor.spatial_root_area_growth", "根节点面积增长阈值", "Root area growth threshold"),
        ("editor.spatial_cpu_coarse_culling", "CPU根节点保守粗筛", "Conservative CPU root culling"),
        ("editor.spatial_maintenance_description", "分帧重整变化场景的空间结构；工作项不代表毫秒或性能收益。关闭时仍保存预设。", "Rebuild a changing scene over several frames. Work items do not imply milliseconds or performance gains. Presets remain saved while disabled."),
    ].into_iter().map(|(key, zh, en)| (key, match language { Language::ZhCn => zh, Language::En => en })).collect()
}
