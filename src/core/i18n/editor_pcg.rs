use super::Language;

pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("editor.pcg", "程序化生成", "Procedural Generation"),
        (
            "editor.pcg_partition_rebuild",
            "重新生成整个植被组",
            "Regenerate Entire Vegetation Group",
        ),
        (
            "editor.pcg_partition_bake",
            "创建 / 重生分块植被 cell",
            "Create / Regenerate Vegetation Cell",
        ),
        (
            "editor.pcg_partition_next",
            "生成下一个有限 cell",
            "Generate Next Finite Cell",
        ),
        (
            "editor.pcg_vegetation_bake",
            "创建 PCG 植被组（选中网格原型）",
            "Create PCG Vegetation Group from Selected Meshes",
        ),
        (
            "editor.pcg_regenerate",
            "按当前配方生成 / 重新生成 PCG",
            "Generate / Regenerate PCG from Current Recipe",
        ),
        ("editor.pcg_recipe", "PCG 散布配方", "PCG Scatter Recipe"),
        (
            "editor.pcg_source_entity_id",
            "源对象 ID",
            "Source Entity ID",
        ),
        ("editor.pcg_seed", "随机种子", "Seed"),
        ("editor.pcg_count", "实例数量", "Instance Count"),
        ("editor.pcg_min", "范围最小 X/Z", "Minimum X/Z"),
        ("editor.pcg_max", "范围最大 X/Z", "Maximum X/Z"),
        ("editor.pcg_height", "放置高度", "Placement Height"),
        (
            "editor.pcg_object_radius",
            "最大对象半径",
            "Maximum Object Radius",
        ),
        ("editor.pcg_min_spacing", "最小间距", "Minimum Spacing"),
        ("editor.pcg_scale_range", "缩放范围", "Scale Range"),
        ("editor.pcg_result", "生成结果", "Generated Result"),
        (
            "editor.pcg_bake_notice",
            "修改配方后，从右键菜单执行生成；普通实体可独立编辑",
            "Bake from the context menu after editing; generated entities remain editable",
        ),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en }))
    .collect()
}
