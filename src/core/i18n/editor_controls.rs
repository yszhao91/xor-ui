//! 专业创作控件共用文案，不以显示文字充当资源或字段身份。
use super::Language;
pub(super) fn messages(language: Language) -> Vec<(&'static str, &'static str)> {
    [
        ("terminal.title", "终端", "Terminal"),
        ("terminal.open", "打开 PowerShell", "Open PowerShell"),
        ("terminal.stop", "停止终端进程", "Stop terminal process"),
        (
            "layout.primary_sidebar",
            "切换主侧栏",
            "Toggle Primary Side Bar",
        ),
        ("layout.panel", "切换面板", "Toggle Panel"),
        (
            "layout.secondary_sidebar",
            "切换次侧栏",
            "Toggle Secondary Side Bar",
        ),
        (
            "layout.maximize_panel",
            "最大化 / 还原面板",
            "Maximize / Restore Panel",
        ),
        (
            "terminal.idle",
            "PowerShell · 尚未启动",
            "PowerShell · Not started",
        ),
        (
            "terminal.starting",
            "正在启动 PowerShell…",
            "Starting PowerShell…",
        ),
        (
            "terminal.input_full",
            "终端输入队列已满，请等待后重试",
            "Terminal input queue is full; wait and retry",
        ),
        ("window.minimize", "最小化", "Minimize"),
        ("window.maximize", "最大化 / 还原", "Maximize / Restore"),
        ("window.close", "关闭窗口", "Close window"),
        (
            "editor.project.loading",
            "正在后台准备项目，当前工作台继续可用",
            "Preparing project in background; current workbench remains available",
        ),
        (
            "editor.project.cancel_load",
            "取消项目加载",
            "Cancel project loading",
        ),
        (
            "editor.render.failed",
            "场景绘制失败，已暂停重复重试；修改资源或运行 render retry 后重试",
            "Scene rendering failed; edit resources or run render retry",
        ),
        (
            "editor.render.retained",
            "保留上次成功画面；准备完成后自动更新",
            "Keeping last accepted scene; updates when ready",
        ),
        (
            "editor.render.waiting",
            "正在后台准备场景，界面可继续操作",
            "Preparing scene in background; editor remains available",
        ),
        (
            "editor.fps.enabled",
            "已开启呈现FPS/CPU帧耗时；这不是GPU计时",
            "Presentation FPS/CPU frame time enabled; not GPU timing",
        ),
        (
            "editor.fps.disabled",
            "已关闭帧率显示",
            "Frame rate display disabled",
        ),
        (
            "editor.fps.toggle",
            "切换帧率显示 (FPS)",
            "Toggle Frame Rate Display (FPS)",
        ),
        ("asset.field.empty", "未指定", "None"),
        (
            "asset.preview.pending",
            "正在准备预览…",
            "Preparing preview…",
        ),
        (
            "asset.preview.unavailable",
            "此资源暂无图像预览",
            "No image preview available",
        ),
        (
            "asset.preview.hdr",
            "HDR 预览：0 EV · Reinhard",
            "HDR preview: 0 EV · Reinhard",
        ),
        (
            "asset.preview.heightfield",
            "高程预览：采样范围归一化",
            "Height preview: normalized sampled range",
        ),
        ("asset.picker.title", "选择资源", "Select asset"),
        (
            "asset.picker.search",
            "搜索资源名称或路径…",
            "Search asset name or path…",
        ),
        ("asset.picker.confirm", "使用所选", "Use selection"),
        ("asset.picker.clear", "清空引用", "Clear reference"),
        ("asset.picker.all_folders", "所有目录", "All folders"),
        (
            "asset.picker.count",
            "类型：{type}  ·  {count} 项资源",
            "Type: {type}  ·  {count} assets",
        ),
        (
            "asset.picker.empty",
            "没有匹配的资源；请调整搜索或导入此类型资源。",
            "No matching assets. Change the search or import this type.",
        ),
        (
            "asset.picker.no_selection",
            "选择一个资源后确认；取消不会修改引用。",
            "Select an asset to confirm. Cancel preserves the reference.",
        ),
        (
            "asset.picker.preview_hint",
            "选择资源以查看预览和路径",
            "Select an asset for preview and path",
        ),
        (
            "asset.picker.unavailable",
            "此资源不可用，请先解决导入错误。",
            "Asset unavailable. Resolve its import error first.",
        ),
        ("editor.material.sampling", "采样与UV", "Sampling and UV"),
        (
            "editor.material.slot.base_color",
            "基础颜色纹理",
            "Base color texture",
        ),
        ("editor.material.slot.normal", "法线纹理", "Normal texture"),
        (
            "editor.material.slot.metallic_roughness",
            "金属/粗糙度纹理",
            "Metallic/roughness texture",
        ),
        (
            "editor.material.slot.occlusion",
            "遮蔽纹理",
            "Occlusion texture",
        ),
        (
            "editor.material.slot.emissive",
            "自发光纹理",
            "Emissive texture",
        ),
        (
            "editor.material.slot.clearcoat_factor",
            "涂层强度纹理",
            "Clearcoat factor texture",
        ),
        (
            "editor.material.slot.clearcoat_roughness",
            "涂层粗糙度纹理",
            "Clearcoat roughness texture",
        ),
        (
            "editor.material.slot.clearcoat_normal",
            "涂层法线纹理",
            "Clearcoat normal texture",
        ),
        (
            "editor.material.slot.specular_factor",
            "高光强度纹理",
            "Specular factor texture",
        ),
        (
            "editor.material.slot.specular_color",
            "高光颜色纹理",
            "Specular color texture",
        ),
        (
            "editor.material.slot.anisotropy",
            "各向异性纹理",
            "Anisotropy texture",
        ),
        (
            "editor.material.slot.sheen_color",
            "绒面颜色纹理",
            "Sheen color texture",
        ),
        (
            "editor.material.slot.sheen_roughness",
            "绒面粗糙度纹理",
            "Sheen roughness texture",
        ),
        ("editor.material.group.clearcoat", "涂层", "Clearcoat"),
        (
            "editor.material.group.specular",
            "高光与折射率",
            "Specular and IOR",
        ),
        ("editor.material.group.anisotropy", "各向异性", "Anisotropy"),
        ("editor.material.group.sheen", "绒面", "Sheen"),
        (
            "editor.material.group.glass",
            "透射与体积",
            "Transmission and volume",
        ),
        ("editor.material.group.graph", "材质图", "Material graph"),
    ]
    .into_iter()
    .map(|(key, zh, en)| (key, if language == Language::En { en } else { zh }))
    .collect()
}
