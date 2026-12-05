# xor-ui

[中文](README.md) · English

A retained-mode Rust UI library for tools, editors and games. Component trees, layout, input, text shaping, workbench components and wgpu presentation share one runtime. Applications keep ownership of their data, commands, documents and history.

**0.2 alpha.** Rust/WASM distribution is being verified per entry point. Source availability, successful compilation and real browser interaction are separate results; no stable production API or crates.io publication is claimed. [GitHub](https://github.com/yszhao91/xor-ui) and [Pages](https://yszhao91.github.io/xor-ui/) have separate deployment and runtime checks.

## Capabilities and boundaries

The revised component lab projects the actual Rust registry into nine searchable domains, with source, live state and light/dark themes. Registered components and infrastructure, demonstrated paths and API-only entries are distinguished. A workbench story connects the original Dock, hierarchy, assets and Inspector; its viewport is explicitly a 2D schematic and host commands are recorded rather than executed. Use `cargo run --example minimal -- --catalog` for the same catalog without a window. See the [demo guide](examples/minimal/README.md) for the precise acceptance scope.

| Layer | Public entry points | Host responsibility |
| --- | --- | --- |
| Components | Button, Input, Checkbox, Slider, Tree, Table, Tabs, Menu and other root exports | Real data, commands and enabled state |
| Layout and feedback | LayoutContainer, FlexBox, ScrollView, Tooltip, Modal | Application layout, interaction and accessibility verification |
| Runtime | `UiRuntime`, `WinitEventAdapter`, `WinitRuntimeHost` | Event loop, redraw, DPI and window lifetime |
| Editor components | `EditorWorkbench`, Inspector, Canvas | Authoring documents, domain tools, undo and assets |
| Presentation | `WgpuBackend`, `UIRenderContext`, shared-frame targets | One device source, external rendering, recovery and release |
| Fonts and clipboard | `FontSystem`, native/Web platform adapters | Font-byte licensing, browser permissions and IME validation |

Use crate-root and `prelude` exports. Wider internal modules require `experimental-api` and can change during 0.x; they are not stable contracts.

## Installation and native use

Finite local acceptance on 2026-12-05: 1,332 library tests passed, with 22 existing ignored tests retained, plus two registry contracts and one example-catalog contract. Six final WASM stories passed actual Chrome input/state/image checks, including hierarchy selection updating the Inspector. Of 44 registrations in nine domains, 23 have example mappings; 21 remain explicitly API-only. A 390px desktop-browser viewport retains native DIP sizing with internal scrolling. The workbench viewport is a 2D schematic; this does not certify a full 3D editor, all component states, Web IME, accessibility or performance.

Use Rust 1.94 or later, wgpu 29 and winit 0.30. Commands below run at the **independent xor-ui repository root**. The library and README are at that root; the minimal host is `examples/minimal.rs` plus `examples/minimal/`. A combined consumer lives in `examples/oss-ui-render-rust/`.

For native Linux builds, CI uses Ubuntu 24.04 with the following dependencies; the Noto fonts support native multilingual font paths. Other distributions need equivalent development libraries, fonts and a usable graphics driver:

```sh
sudo apt-get install -y libfontconfig1-dev libwayland-dev libxkbcommon-dev fonts-noto-core fonts-noto-cjk fonts-noto-color-emoji
```

The exported repository includes manifests, public resources and dependency records. Copying only the original Xor crate directory does not create an independent distribution. A sibling application can start with:

```toml
[dependencies]
xor-ui = { path = "../xor-ui" }
```

For Git use, pin the full published `rev` and copy **all application-root patches from `EXPORT.md`**, including Naga, NagaOil and winit. A dependency's patch table does not propagate to its consumers. UI's public infrastructure, such as xor-gpu, xor-document and xor-math, comes from one xor-render revision; algorithms come from one RCMG revision. Use those same revisions for direct dependencies. Mixing path/Git sources creates different public types and device identities.

```rust
use xor_ui::{Button, ButtonConfig, Input, InputConfig, LayoutContainer, UiRuntime};

fn create_ui() -> UiRuntime {
    let mut root = LayoutContainer::new(640.0, 360.0);
    root.add_child(Box::new(Button::new(
        ButtonConfig::new("Run").on_click(|| println!("clicked")),
    )));
    root.add_child(Box::new(Input::new(
        InputConfig::default().placeholder("Type a command"),
    )));
    UiRuntime::new(root)
}
```

This function only constructs components and the runtime. The [minimal example](examples/minimal/README.md) provides the real window, events and drawing:

```sh
cargo run -p xor-ui --example minimal
cargo run -p xor-ui --example minimal -- controls
cargo test -p xor-ui --lib
cargo doc -p xor-ui --no-deps --open
```

The native default has a button and text input; controls/data/layout/feedback/workbench are five additional stories. The browser starts controls automatically with the bundled open font; `?manual=1` retains explicit font selection. Native fonts come from the system; commercial fonts are not redistributed. Continuous example redraw does not prove optimized idle power use.

## WebAssembly and JavaScript

Rust browser applications use the same components and runtime. Initialize the GPU with `WgpuBackend::new_async`; the native synchronous constructor waits on the same implementation. Do not block the browser event loop with `pollster::block_on`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.118 --locked
cargo build -p xor-ui --example minimal --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/debug/examples/minimal.wasm --target web --out-dir examples/minimal/pkg
python -m http.server 8080 --directory examples/minimal
```

Match wasm-bindgen CLI to the lockfile (currently 0.2.118). If reusing a custom `CARGO_TARGET_DIR`, use its actual output path. Serve through localhost/HTTPS; WebGPU requires a secure context. WASM output does not mean the entire Rust API has JavaScript bindings: the minimal example supplies its own limited JS startup boundary. See [integration details](docs/RUST_WEB_INTEGRATION.md) for the host and resource contract.

## Shared rendering and platform limits

The combined Rust/Web consumer at `examples/oss-ui-render-rust/` uses the same GPU context for UI and scene rendering. This path is relative to the independent repository root (or the Xor workspace root during development). External callbacks encode through `render_with_external_typed_async`; the host submits and presents once. Do not introduce a second device, submit from the callback, or hide candidate-resource failures.

| Area | Current boundary |
| --- | --- |
| Native | winit events, system font/clipboard integration and shared wgpu presentation |
| Browser | WebGPU, secure context and explicit font resources; clipboard needs gestures/permissions |
| OS facilities | PowerShell, child processes, arbitrary local paths and desktop decorations do not automatically become browser features |
| Input/accessibility | Web Chinese IME composition/candidate integration is not complete; screen readers, mobile touch and extended recovery require separate verification |

Existing finite browser checks cover selected controls, selections, tabs, feedback and asynchronous frame behavior. They do not certify every interaction of every component, Canvas integration, all device-recovery paths or all platforms. Ignored tests are not passed tests.

## Documentation and Pages

After building the actual browser package:

```sh
cargo doc --no-deps -p xor-ui
python scripts/build_site.py --output _site
python -m http.server 8080 --directory _site
```

The exporter supplies the site scripts and workflow. The builder runs neither Cargo nor wasm-bindgen; it needs the actual `examples/minimal/pkg` package and `target/doc/xor_ui/index.html`. Use a new output directory. Demos are at `demos/`, API docs at `api/xor_ui/`; relative resources support the `/xor-ui/` project path. Distribute the example's font assets together with their OFL, attribution and source records, never the user's chosen/system fonts.

Select GitHub Actions as the repository's Pages source. The workflow builds real WASM, API docs and the site before deployment; PRs only build. A generated site or successful deployment does not prove live interaction. Coverage and outstanding limits must follow actual results rather than the number of indexed modules.

Contributions should include the commit, platform/GPU/browser version, minimal tree, input sequence and original error. Reuse the existing runtime and drawing owner; run affected tests, formatting and strict Clippy. In Xor, inspect actual target capacity and reuse the main build directory with `CARGO_INCREMENTAL=0`.

[MIT licensed](LICENSE); [third-party notices](THIRD_PARTY_NOTICES.md) describe separate icon, font and upstream-code obligations.
