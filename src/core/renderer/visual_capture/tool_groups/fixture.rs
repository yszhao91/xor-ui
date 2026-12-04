//! 混合组真实组件夹具与原逻辑DPI合同下的离屏适配。
use super::*;
pub(super) fn tools() -> Vec<CommandPaletteItem> {
    [
        (
            "transform",
            "变换",
            S::IconsOnly,
            [
                ("move", "移动", I::Move3D),
                ("rotate", "旋转", I::Rotate3D),
                ("scale", "缩放", I::Scale),
            ],
        ),
        (
            "draw",
            "绘制",
            S::IconAndText,
            [
                ("line", "线段", I::Line),
                ("circle", "圆", I::Circle),
                ("curve", "曲线", I::Curve),
            ],
        ),
        (
            "file",
            "文件",
            S::IconsOnly,
            [
                ("save", "保存", I::Save),
                ("undo", "撤销", I::Undo),
                ("redo", "重做当前工程所选几何约束装配与材质修改", I::Redo),
            ],
        ),
    ]
    .into_iter()
    .flat_map(|(id, label, style, items)| {
        items.into_iter().map(move |(key, title, icon)| {
            CommandPaletteItem::new(key, title)
                .icon(icon)
                .shortcut(if key == "save" {
                    "Ctrl+S"
                } else {
                    "Ctrl+Shift+Z"
                })
                .disabled(key == "redo")
                .tool_group(id, label, style)
        })
    })
    .collect()
}
pub(super) fn toolbar(width: f32) -> Toolbar {
    let mut items = Vec::new();
    let mut group = String::new();
    for command in tools() {
        let id = command.group_key();
        if id != group {
            items.push(ToolbarItem::group(&id, &command.group, command.group_style).active(true));
            group = id;
        }
        items.push(
            ToolbarItem::button(&command.action_id, &command.label, 120.0)
                .icon(command.icon.unwrap())
                .tooltip(format!("{} · {}", command.label, command.shortcut.unwrap()))
                .disabled(command.disabled),
        );
    }
    let mut toolbar = Toolbar::with_config(
        items,
        ToolbarConfig {
            appearance: ToolbarAppearance::GroupFlow,
            keyboard_navigation: true,
            show_tooltips: false,
            ..Default::default()
        },
    )
    .position(24.0, 24.0)
    .size(width, 520.0);
    toolbar.update_transform(&Transform2D::identity());
    toolbar
}
pub(super) fn frame(
    runtime: &mut UiRuntime,
    ctx: &mut UIRenderContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> Vec<u8> {
    ctx.clear();
    let background = ctx.theme.colors.bg_container;
    let rect = Rect::new(0.0, 0.0, 600.0, 560.0);
    ctx.fill_rounded_rect(rect, rect.width, rect.height, 0.0, background);
    runtime.render(ctx);
    // 原生产context宽高是逻辑像素；旧capture入口把其作为物理附件。
    // 只在绘制已封口后临时适配回读大小，Tooltip/剪裁布局不能看见物理尺寸。
    let logical = (ctx.width, ctx.height);
    ctx.width = (logical.0 as f32 * ctx.scale_factor) as u32;
    ctx.height = (logical.1 as f32 * ctx.scale_factor) as u32;
    let pixels = draw::capture(device, queue, ctx);
    (ctx.width, ctx.height) = logical;
    pixels
}
pub(super) fn save(output: &str, name: &str, ctx: &UIRenderContext, pixels: &[u8]) {
    image::save_buffer(
        Path::new(output).join(name),
        pixels,
        (ctx.width as f32 * ctx.scale_factor) as u32,
        (ctx.height as f32 * ctx.scale_factor) as u32,
        image::ColorType::Rgba8,
    )
    .unwrap();
}
