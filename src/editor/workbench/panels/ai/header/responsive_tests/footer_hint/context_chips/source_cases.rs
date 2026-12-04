//! After9+clone1及原File42投影语境；真实Move准入后用原模型API换源。
use super::*;
use crate::editor::workbench::{EditorAssetModel, EditorWorkspaceSessionTab};
#[path = "source_cases/fixture.rs"]
mod source_fixture;

#[derive(Clone, Copy)]
enum Change {
    Entity,
    Asset,
    Mention,
    Conversation,
    Project,
}

fn workspace(runtime: &mut UiRuntime, id: &str) {
    assert!(root(runtime).set_workspace_sessions(
        vec![EditorWorkspaceSessionTab {
            id: id.into(),
            title: "同名项目".into(),
            modified: false,
        }],
        id.into(),
    ));
    assert_eq!(
        root(runtime).read_state(|state| state.workspace_session_id.as_deref().map(str::to_owned)),
        Some(id.into()),
        "必须走原宿主setter的共享会话事实，不能手改收据或用项目名"
    );
}

fn input_unchanged(runtime: &mut UiRuntime, before: &Original) {
    let after = original(runtime);
    assert_eq!(after.input, before.input);
    assert_eq!(after.draft, before.draft);
    assert_eq!(after.generation, before.generation);
    assert_eq!(after.selection, before.selection);
    assert_eq!(after.undo, before.undo);
    assert_eq!(after.ime, before.ime);
    assert_eq!(after.body_selection, before.body_selection);
}

fn chip(runtime: &mut UiRuntime, key: &str) -> (String, Rect) {
    let panel = bounds_for(runtime, "ai_assistant");
    root(runtime).read_state(|state| {
        let chip = crate::editor::workbench::panels::ai::context::chips(panel, state)
            .into_iter()
            .find(|chip| chip.key == key)
            .expect("必须有原事实投影的Context目标");
        (chip.label, chip.bounds)
    })
}

fn hover(runtime: &mut UiRuntime, ctx: &mut UIRenderContext, key: &str) -> Rect {
    let (title, bounds) = chip(runtime, key);
    assert!(ctx.measure_text(&title, 13.0) < 280.0);
    seed_tooltip_title(ctx, &title);
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        bounds.x + 8.0,
        bounds.y + 8.0,
    )));
    runtime.render(ctx);
    assert_eq!(
        root(runtime).read_state(|state| state.ai_transcript.workbench.action_hover()),
        Some(key),
        "必须先通过实际原Runtime Move命中，而非直接写Toolbar/收据"
    );
    assert!(
        crate::editor::workbench::panels::ai::header::responsive_tests::tooltip_edges::assert_geometry(ctx)
            .is_some(),
        "After9真实正向Tooltip准入；原无hover产品不能冒充这个Before"
    );
    bounds
}

fn exercise(change: Change) {
    let (mut runtime, mut ctx, _, _) = prepare(140.0);
    workspace(&mut runtime, "context-session-a");
    let sources = source_fixture::install(&mut runtime);
    let (a, b) = (sources.entity_a, sources.entity_b);
    assert_ne!(a, b);
    let assets = sources.assets;
    let asset_b = assets[1].id.clone();
    assert_ne!(assets[0].id, asset_b);
    let root_path = sources.root_path;
    if matches!(change, Change::Mention) {
        root(&mut runtime).with_state(|state| {
            let end = state.ai_input.caret_grapheme_index();
            state
                .ai_input
                .replace_grapheme_range(0, end, &format!("@entity:{a} "))
                .unwrap();
        });
    }
    if matches!(change, Change::Project) {
        root(&mut runtime).enable_project_browser("同名项目");
    }
    runtime.synchronize();
    ctx.clear();
    runtime.render(&mut ctx);
    let key = match change {
        Change::Asset => "asset_context",
        Change::Project => "project_context",
        _ => "scene_context",
    };
    let (label, _) = chip(&mut runtime, key);
    ctx.clear();
    let bounds = hover(&mut runtime, &mut ctx, key);
    let focus = runtime.focused();
    let tab = root(&mut runtime)
        .panel_tab_instance("ai_assistant")
        .unwrap();
    match change {
        Change::Entity => {
            assert!(root(&mut runtime).set_selected_entity_id(&b));
        }
        Change::Asset => {
            assert!(
                root(&mut runtime).replace_asset_model(
                    EditorAssetModel::new(root_path, assets).selected(asset_b)
                )
            );
        }
        Change::Mention => root(&mut runtime).with_state(|state| {
            let end = state.ai_input.caret_grapheme_index();
            state
                .ai_input
                .replace_grapheme_range(0, end, &format!("@entity:{b} "))
                .unwrap();
        }),
        Change::Conversation => {
            let mut model = root(&mut runtime).read_state(|state| state.ai_model.clone());
            model.conversation_id = "other-conversation".into();
            assert!(root(&mut runtime).set_ai_model(model));
        }
        Change::Project => workspace(&mut runtime, "context-session-b"),
    }
    assert_eq!(
        chip(&mut runtime, key),
        (label, bounds),
        "必须原名/几何相同，只换实际身份"
    );
    let expected = original(&mut runtime);
    // 原render不自动synchronize，不能在这一帧借旧hover画新对象的提示。
    ctx.clear();
    runtime.render(&mut ctx);
    assert!(
        ctx.ordered_render_segments()
            .into_iter()
            .all(|segment| segment.z_index < crate::RenderLayer::TOOLTIP.z_index()),
        "来源已变而尚未同步，也不得用旧hover绘制新事实标题"
    );
    input_unchanged(&mut runtime, &expected);
    ctx.clear();
    runtime.synchronize();
    runtime.render(&mut ctx);
    assert_eq!(runtime.focused(), focus);
    assert_eq!(
        root(&mut runtime).panel_tab_instance("ai_assistant"),
        Some(tab)
    );
    input_unchanged(&mut runtime, &expected);
    assert!(root(&mut runtime).take_host_commands().is_empty());
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_transcript.workbench.action_hover()),
        None,
        "原实体/资源/mention/会话/项目来源变化必须撤旧hover，不能把同名当身份"
    );
    assert!(
        ctx.ordered_render_segments()
            .into_iter()
            .all(|segment| { segment.z_index < crate::RenderLayer::TOOLTIP.z_index() })
    );
    // 新的真实Move可以取得新源；不能用永久禁用提示掩盖撤旧要求。
    ctx.clear();
    hover(&mut runtime, &mut ctx, key);
    input_unchanged(&mut runtime, &expected);
}

#[test]
fn ai_context_source_entity_same_name_new_id_revokes_old_hover() {
    exercise(Change::Entity);
}
#[test]
fn ai_context_source_asset_same_name_new_id_revokes_old_hover() {
    exercise(Change::Asset);
}
#[test]
fn ai_context_source_mention_same_name_new_id_revokes_old_hover() {
    exercise(Change::Mention);
}
#[test]
fn ai_context_source_conversation_change_revokes_old_hover() {
    exercise(Change::Conversation);
}
#[test]
fn ai_context_source_project_same_name_new_session_revokes_old_hover() {
    exercise(Change::Project);
}

#[test]
fn ai_context_source_unknown_project_cannot_reuse_missing_session_identity() {
    let (mut runtime, mut ctx, _, _) = prepare(140.0);
    workspace(&mut runtime, "context-session-a");
    root(&mut runtime).enable_project_browser("同名项目");
    runtime.synchronize();
    runtime.render(&mut ctx);
    ctx.clear();
    hover(&mut runtime, &mut ctx, "project_context");
    assert!(root(&mut runtime).set_workspace_sessions(Vec::new(), String::new()));
    assert_eq!(
        root(&mut runtime).read_state(|state| state.workspace_session_id.clone()),
        None
    );
    ctx.clear();
    runtime.synchronize();
    runtime.render(&mut ctx);
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_transcript.workbench.action_hover()),
        None
    );
    let (_, bounds) = chip(&mut runtime, "project_context");
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(
        bounds.x + 8.0,
        bounds.y + 8.0,
    )));
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_transcript.workbench.action_hover()),
        None,
        "缺失项目身份不能用None==None签发新project hover"
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}
