use std::hint::black_box;
use std::time::Instant;

use xor_ui::{
    Button, Component, EditorEntity, EditorSceneModel, EditorWorkbench, FontSystem,
    InspectorDocument, Point, PointerButton, PointerPhase, Theme, UIRenderContext, UiEvent,
    UiRuntime,
};

fn main() {
    event_dispatch_baseline();
    editor_workbench_baseline();
    editor_hierarchy_10k_baseline();
    text_shaping_baseline();
}

fn event_dispatch_baseline() {
    const ITERATIONS: usize = 10_000;
    let mut runtime = UiRuntime::new(Button::primary("Benchmark").size(120.0, 40.0));
    let event = UiEvent::pointer(
        Point::new(20.0, 20.0),
        PointerButton::Left,
        PointerPhase::Move,
    );

    let started = Instant::now();
    for _ in 0..ITERATIONS {
        black_box(runtime.dispatch_event(black_box(&event)));
    }
    report("10k runtime dispatch", started, ITERATIONS);
}

fn text_shaping_baseline() {
    const ITERATIONS: usize = 10_000;
    let Ok(fonts) = FontSystem::new() else {
        eprintln!("text shaping baseline skipped: no usable system font");
        return;
    };

    let sample = "Xor UI 游戏编辑器 · e\u{301} · مرحبًا · 🎮";
    black_box(fonts.shape_text(sample, 14.0));
    let started = Instant::now();
    for _ in 0..ITERATIONS {
        black_box(fonts.shape_text(black_box(sample), 14.0));
    }
    report("10k cached text shaping", started, ITERATIONS);
}

fn editor_workbench_baseline() {
    const ITERATIONS: usize = 120;
    let mut workbench = EditorWorkbench::new(1440.0, 900.0);
    let mut context = UIRenderContext::new_headless(1440, 900, Theme::dark());

    Component::render(&mut workbench, &mut context);
    let started = Instant::now();
    for _ in 0..ITERATIONS {
        context.clear();
        Component::render(black_box(&mut workbench), black_box(&mut context));
    }
    report("120 editor workbench frames", started, ITERATIONS);
}

fn editor_hierarchy_10k_baseline() {
    const ENTITY_COUNT: usize = 10_000;
    const ITERATIONS: usize = 30;
    let entities = (0..ENTITY_COUNT)
        .map(|index| {
            let entity = EditorEntity::new(format!("entity_{index}"), format!("Entity {index}"));
            if index == 0 {
                entity
            } else {
                entity.with_parent("entity_0")
            }
        })
        .collect::<Vec<_>>();
    let documents = entities
        .iter()
        .map(|entity| InspectorDocument::new(vec![entity.id.clone()], Vec::new()))
        .collect();
    let model = EditorSceneModel::new(entities, documents).selected(["entity_9999"]);
    let mut workbench = EditorWorkbench::new(1440.0, 900.0);
    assert!(workbench.replace_scene_model(model));
    let mut context = UIRenderContext::new_headless(1440, 900, Theme::light());

    Component::render(&mut workbench, &mut context);
    let started = Instant::now();
    for _ in 0..ITERATIONS {
        context.clear();
        Component::render(black_box(&mut workbench), black_box(&mut context));
    }
    report("30 editor frames with 10k hierarchy", started, ITERATIONS);
}

fn report(name: &str, started: Instant, iterations: usize) {
    let elapsed = started.elapsed();
    println!(
        "{name}: {iterations} iterations in {elapsed:?} ({:?}/iteration)",
        elapsed / iterations as u32
    );
}
