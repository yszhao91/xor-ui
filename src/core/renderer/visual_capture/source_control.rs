//! SCM视觉回归复用实际产品Profile、组件与GPU绘制；列表数据为明确的展示夹具。
use super::{UIRenderContext, draw, profile};
use crate::*;
use std::{path::Path, sync::Arc};

fn model() -> EditorToolPanelModel {
    let mut model = EditorToolPanelModel::new("source_control", "源代码管理");
    model.presentation = EditorToolPanelPresentation::SourceControl;
    model.summary = "master · 00149eac".into();
    let mut commit = EditorToolSection::new("commit", "提交");
    commit
        .items
        .push(EditorToolPanelItem::Field(EditorToolField::new(
            "message",
            "提交说明",
            EditorToolFieldKind::Text(EditorToolTextField {
                multiline: true,
                placeholder: "消息（提交更改）".into(),
                ..Default::default()
            }),
        )));
    model.sections.push(commit);
    for (id, title, paths) in [
        (
            "staged",
            "暂存的更改 (1)",
            vec![("src/application.rs", "M ")],
        ),
        (
            "changes",
            "更改 (3)",
            vec![
                ("src/code_editor/windows.rs", " M"),
                ("docs/README.md", " M"),
                ("main.ts", "??"),
            ],
        ),
    ] {
        let mut section = EditorToolSection::new(id, title);
        section.collapsible = true;
        let mut table = EditorToolTable::new(id);
        table.columns = vec![
            EditorToolTableColumn::new("path", "文件"),
            EditorToolTableColumn::new("status", "状态"),
        ];
        table.selection.mode = EditorToolTableSelectionMode::Single;
        for (path, status) in paths {
            let mut row = EditorToolTableRow::new(path);
            row.cells.insert("path".into(), path.into());
            row.cells.insert("status".into(), status.into());
            table.rows.push(row);
        }
        section.items.push(EditorToolPanelItem::Table(table));
        model.sections.push(section);
    }
    for id in ["commit", "refresh", "stage", "unstage", "diff"] {
        model.actions.push(EditorToolActionSpec::new(
            id,
            if id == "commit" { "提交" } else { id },
        ));
    }
    model
}

#[test]
#[ignore = "真实GPU绘制SCM，需先导出产品Profile；不是原生窗口或Git后台验收"]
fn source_control_visual_capture() {
    let output = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("请设置证据目录");
    let profile = profile::load(&output);
    assert!(profile.compact_shell);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    std::fs::write(Path::new(&output).join("scm-gpu.json"), serde_json::to_vec_pretty(&serde_json::json!({"adapter":format!("{:?}",adapter.get_info()), "scope":"生产Profile/SCM组件与WGSL，夹具列表，非原生窗口"})).unwrap()).unwrap();
    for (name, theme, scale) in [
        ("dark", editor_dark_theme(), 1.),
        ("light", editor_light_theme(), 1.),
        ("dark-150", editor_dark_theme(), 1.5),
    ] {
        set_theme(theme.clone());
        let mut workbench = EditorWorkbench::new_with_profile(1200., 800., profile);
        workbench.register_tool_panel(
            EditorPanelDescriptor {
                id: "source_control".into(),
                label: "源代码管理".into(),
                category: "project".into(),
                allow_close: true,
                allow_detach: false,
            },
            "explorer",
            DockDirection::Center,
        );
        assert!(workbench.set_tool_panel_model(model()));
        workbench.update_transform(&Transform2D::identity());
        workbench.layout();
        let mut runtime = UiRuntime::new(workbench);
        // 真实命中更新hover，展示行内操作；不模拟Git状态变化。
        runtime.dispatch_event(&UiEvent::pointer_move(Point::new(180., 294.)));
        let (width, height) = ((1200. * scale) as u32, (800. * scale) as u32);
        let mut ctx = UIRenderContext::new_with_scale_factor(
            width,
            height,
            scale,
            theme,
            Arc::clone(&device),
            Arc::clone(&queue),
        )
        .unwrap();
        runtime.render(&mut ctx);
        image::save_buffer(
            Path::new(&output).join(format!("scm-{name}.png")),
            &draw::capture(&device, &queue, &ctx),
            width,
            height,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
    reset_theme();
}
