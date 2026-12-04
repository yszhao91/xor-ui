//! 原生文件目录与模板菜单的可本地化名称。
use super::Language;
use std::collections::HashMap;
pub(super) fn messages(language: Language) -> HashMap<&'static str, &'static str> {
    [
        ("editor.file.properties", "文件属性", "File Properties"),
        ("editor.file.readonly", "只读", "Read-only"),
        (
            "editor.file.buffer",
            "UTF-8编辑缓冲",
            "UTF-8 editing buffer",
        ),
        (
            "editor.resource.readonly",
            "只读资源预览",
            "Read-only resource preview",
        ),
        (
            "editor.resource.provider_hint",
            "此格式暂无可用的专用编辑器。",
            "No dedicated editor is available for this format.",
        ),
        ("native.group.space", "空间与工程", "Space & Engineering"),
        ("native.group.media", "材质与媒体", "Materials & Media"),
        ("native.group.logic", "行为与界面", "Logic & UI"),
        ("native.group.world", "世界生成", "World Generation"),
        ("native.group.data", "数据与运行", "Data & Runtime"),
        ("native.legacy_templates", "场景模板", "Scene Templates"),
        (
            "native.invalid_suffix",
            "后缀与所选原生模板不一致，请选择对应类型",
            "Extension does not match the selected document type",
        ),
        ("native.type.xor.project", "项目入口", "Project"),
        ("native.type.xor.scene", "通用场景", "Scene"),
        ("native.type.xor.model", "模型定义", "Model"),
        ("native.type.xor.direct-model", "直接模型", "Direct Model"),
        (
            "native.type.xor.parametric-model",
            "参数与约束模型",
            "Parametric & Constraint Model",
        ),
        ("native.type.xor.assembly", "机械装配定义", "Assembly"),
        ("native.type.xor.sketch", "可复用草图", "Sketch"),
        (
            "native.type.xor.constraint",
            "独立约束与求解定义",
            "Constraint",
        ),
        ("native.type.xor.generator", "程序化生成定义", "Generator"),
        ("native.type.xor.study", "研究与分析定义", "Study"),
        ("native.type.xor.drawing", "工程图与标注", "Drawing"),
        ("native.type.xor.material", "渲染材质", "Material"),
        (
            "native.type.xor.engineering-material",
            "工程材料",
            "Engineering Material",
        ),
        (
            "native.type.xor.physics-material",
            "物理接触材质",
            "Physics Material",
        ),
        ("native.type.xor.texture", "纹理定义", "Texture"),
        ("native.type.xor.skeleton", "骨架定义", "Skeleton"),
        ("native.type.xor.animation", "动画片段", "Animation"),
        (
            "native.type.xor.animation-graph",
            "动画控制图",
            "Animation Graph",
        ),
        ("native.type.xor.behavior", "行为定义", "Behavior"),
        ("native.type.xor.sequence", "时间序列编排", "Sequence"),
        ("native.type.xor.audio-graph", "音频图", "Audio Graph"),
        ("native.type.xor.effect", "视觉特效定义", "Effect"),
        ("native.type.xor.ui", "UI界面定义", "Ui"),
        ("native.type.xor.terrain", "地形定义", "Terrain"),
        (
            "native.type.xor.environment",
            "环境与照明定义",
            "Environment",
        ),
        ("native.type.xor.vegetation", "植被与散布定义", "Vegetation"),
        ("native.type.xor.table", "类型化数据表", "Table"),
        ("native.type.xor.schedule", "计划与任务定义", "Schedule"),
        ("native.type.xor.events", "持久业务事件记录", "Events"),
        ("native.type.xor.run", "运行配置", "Run"),
        ("native.type.xor.state", "运行检查点", "State"),
        ("native.type.xor.result", "冻结求值结果", "Result"),
        ("native.type.xor.report", "报告定义", "Report"),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::En { en } else { zh }))
    .collect()
}
