//! 静态GI沿原消息表；外部输入与尚未实现的baker明确分开。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        (
            "editor.lightmap_description",
            "外部烘焙HDR与第二UV；来源变更需重新烘焙",
            "External baked HDR with UV2; source changes require rebaking",
        ),
        (
            "editor.lightmap_title",
            "静态间接光",
            "Static indirect lighting",
        ),
        (
            "editor.lightmap_enabled",
            "使用外部光照图",
            "Use external lightmap",
        ),
        (
            "editor.lightmap_source",
            "外部烘焙来源",
            "External bake source",
        ),
        (
            "editor.lightmap_stale",
            "来源已变更，需要外部重烘焙",
            "Source changed; external rebake required",
        ),
        (
            "editor.lightmap_atlas",
            "光照图区域（UV2）",
            "Lightmap region (UV2)",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| {
        (
            key,
            match language {
                Language::ZhCn => zh,
                Language::En => en,
            },
        )
    })
    .collect()
}
