# xor-ui 与 xor-render：独立 Rust / WASM 接入

这是独立 workspace 的消费者，不依赖 xor-app。[src/composition.rs](src/composition.rs)提供帧外 `prepare_scene_renderer` 与同帧 `draw_scene_and_ui`：从 UI 取得真实 `Arc<xor_gpu::GpuContext>`、颜色视图格式和采样数，再调用原 Renderer 初始化与 `render_frame_async`。

原生 [src/native.rs](src/native.rs) 是单窗口薄宿主：一次初始化 Renderer，渲染程序立方体、地面和方向光，并在同一目标叠加可点击的真实 xor-ui Button。[src/scene.rs](src/scene.rs) 只提供消费者自有场景数据，不复制网格或光照算法、不读私有资产。**原生 r2 已编译并初始化，但隐藏窗口未派发重绘，进程被停止，未取得 Presented，不算通过；当前调度修复待复验。** 下面命令是复验入口。本例没有 Web 页面或 wasm-bindgen 导出，Web 编译只验证 Rust 接线。

## 依赖与目录

从 **Xor 根**或**独立 xor-ui 仓库根**运行相同路径的 manifest：

```powershell
cargo check --manifest-path examples/oss-ui-render-rust/Cargo.toml --lib
cargo check --manifest-path examples/oss-ui-render-rust/Cargo.toml --lib --target wasm32-unknown-unknown
cargo check --manifest-path examples/oss-ui-render-rust/Cargo.toml --bin oss-ui-render-rust
cargo run --manifest-path examples/oss-ui-render-rust/Cargo.toml
# 有界真实 GPU 验收：隐藏窗口，两次 Presented 后正常退出。
cargo run --manifest-path examples/oss-ui-render-rust/Cargo.toml -- --hidden --frames 2
```

需要 Rust 1.94+，WASM 首次安装 `rustup target add wasm32-unknown-unknown`。Xor 内先通过实际 target 的原空间准入，保持 `CARGO_INCREMENTAL=0`，复用统一 target。独立消费者生成自己的锁，锁定之后相同快照加 `--locked`。

原树 manifest 用 `../../crates/*`。导出归属 xor-ui，导出工具将 UI 改为仓库根路径，将 Renderer/GPU 改为同一 xor-render Git revision（本地联调导出则使用相邻仓库）。不要混用来源或不同 revision。

默认打开可见窗口，关闭按钮结束程序；点击画面左上角按钮应输出 `XOR_UI_RENDER_BUTTON:clicked`。`--hidden` 明确创建不可见窗口，必须配合正整数 `--frames`；只有真实 `FrameStatus::Presented` 计数，初始化、场景编码或提交失败输出原错误并以失败退出。成功初始化输出场景数据数量及附件配置，每帧输出 `XOR_UI_RENDER_FRAME:Presented`。这些标记不代替图像检查：应另外核对立方体/地面与 UI 两层实际可见；隐藏帧不证明用户可见画面或按钮交互已验收。

隐藏窗口使用原事件循环 `about_to_wait` 推进同一绘制函数，按 16 ms 最小间隔调度，忽略隐藏窗口的 `RedrawRequested`，避免重复计数。任何 `--frames` 模式从 `READY` 后计 30 秒期限；返回非 `Presented` 立即失败，期限内未完成也失败退出。可见默认模式没有此期限，仍按重绘事件绘制。这是事件调度期限，不能抢占原生 `pollster` 或驱动内部阻塞；自动化执行仍应设置进程级超时。r2 原始停止记录保留于 `ui-render-consumer-native-r2.log`，本修复尚无新的通过记录。

最终应用自己的根 manifest 必须配置 `naga`、`naga_oil`、`winit` 补丁，准确声明见发行 `EXPORT.md`。库的根 patch 不向消费者传递。直接依赖的 xor-gpu 和 UI/Renderer 间必须是同一个 Rust 类型与实际 Arc，不能仅靠相同版本号认为相同来源。

## 初始化

1. 原 UI 宿主安装授权字体，等待 `WgpuBackend::new_async(&window)`。
2. 在第一帧前调用本示例 `prepare_scene_renderer(&backend, config).await`。
3. 宿主持久保留 backend、UI context、Renderer；把作者 CPU 场景和资产交给 Renderer。
4. 每帧只借原 UI 帧目标编码，不另建 Surface/Device，也不每帧重新初始化 Renderer。

浏览器使用原事件循环和本地异步任务，不能使用 `pollster::block_on`。从 JavaScript 启动 UI 的示例在 xor-ui 的 `examples/minimal`；这个消费者本身没有 wasm-bindgen 导出。

## 同帧异步绘制接线

`draw_scene_and_ui` 已落在本消费者源码，通过原 `render_with_external_typed_async` 借入目标，把 `target.encoder` 和颜色附件原样交给 Renderer 的 `render_frame_async`。该入口同时覆盖真实场景编码、参与者登记、错误传播与 UI 叠层，最终提交仍只有 UI。宿主调用形式如下：

```rust
use oss_ui_render_rust::{demo_request, demo_scene, draw_scene_and_ui, prepare_scene_renderer};
use xor_render::production::ProductionRendererConfig;

// 帧外只准备一次；backend 来自现有 UI 宿主。
let mut renderer = prepare_scene_renderer(&backend, ProductionRendererConfig::default()).await?;
renderer.replace_scene(demo_scene());
// 每帧先完成原 UiRuntime 的 layout/render，保留原 UI context。
let requests = [demo_request(physical_width, physical_height)];
let status = draw_scene_and_ui(&mut backend, &mut ui, &mut renderer, &requests).await?;
```

宿主请求须匹配当前 Canvas 的物理像素范围和相机。UI 完成最终 submit/present；回调不得再次提交。准备完成的纯同步路径仍可用原 `render_with_external_typed`；浏览器按需资源准备必须走异步链。

原生示例在事件循环外层用 `pollster` 等待同一异步调用，并按输入/尺寸变化重绘；可见有界模式主动请求下一帧，隐藏有界模式由上述等待节拍推进。它是最小装配，未提供原生异步后台事件调度或自动设备恢复，不代表生产长任务响应能力。浏览器宿主必须使用 `spawn_local`/原事件循环并排队事件，不能照搬此原生等待器；通用 `draw_scene_and_ui` 本身不使用阻塞器或平台线程。

原 `about_to_wait` 另通过 `WinitRuntimeHost::tick` 推进同一个 UiRuntime 的组件动画；只按其脏状态请求重绘，不增加时钟/计时器。活动动画沿原 Component 子树钩子推进，结束后不持续请求帧；场景自身需要连续动画时仍由应用明确调度。本消费者及 minimal 已接入口，不代表 Xor App 全部宿主已迁移。该动画接线待主线验证。

等待期间排队 resize/redraw；不要跨 await 保持会在事件回调中再次借用的 RefCell。取消或外部错误丢弃整帧、取消参与者发布。同步入口已取出的健康 Surface 沿原 clear-only 归还；异步入口在所有平台使用缓存自有颜色纹理，成功后才在无 await 的步骤中取得当前 Surface，经共享 GPU 全屏绘制传递颜色并统一提交/呈现，不要求 Surface 的 `COPY_DST`。异步取消时没有待归还的 Surface。`PreparedOffscreen` 不算窗口已呈现。

原生持 Surface 跨 await 后发生设备失效，曾在 wgpu 29 丢弃该图像时 panic；同源延后取帧修复已按原注入输入复验通过。`ui-native-async-frame-r3.log` 为真实 GPU 专项 **1 通过、0 失败/忽略**，原 r1/r2 失败保留；测试预置独立提交并读回，不依赖取消帧顺带刷新。它不代表已关闭同步取帧后的全部设备竞态，也不等于本消费者的组合绘制已完成设备验收。

默认 UI 全库本轮为 **1,328 通过、22 忽略、0 失败**；22 项忽略不能计为通过，原生 async 专项另行显式运行。共享 GPU/UI 的严格 Clippy r2 已通过；本独立组合消费者自身的严格 Clippy 尚未验收，不能沿用依赖库的结果。

2026-12-02，UI `minimal/?async-frame=1` 已在本地 Chrome 通过真实 setTimeout 恢复、异步呈现、后续同步帧和按钮/英文输入；Renderer 独立页面也通过出图/重绘，共享 `xor-gpu` 23 项原生测试含 blit 像素合同全过。这些结果分别属于各自真实入口，**不等于本消费者的新增组合场景已验收通过**。浏览器中文 IME 组合输入/候选窗尚未接通。旧验证字体经文件选择本地读取、不随发行物分发；UI minimal 现另提供随例分发的 3.28 MiB 开源 `Xor UI Demo Sans`，按 OFL 1.1 保留许可/版权/来源，basic 与 controls 两份 `ui-bundled-font-*-r1` 记录已验证一键启动、中文字形和指定交互。这也不代替本原生组合窗口验收。

## 设备恢复

宿主为相同 backend/context 槽长期保存一个 `WgpuDeviceRecoveryState`。原 `recover_device_slot_async` 保存首个真实故障，退休回调丢弃旧 Renderer/GPU 资源，作者 CPU 数据保留。取消/失败后以同一状态重试，不伪造失效、不盲目把空槽当健康。

新 UI backend/context 发布后，重新取得设备来源、格式和采样数，调用帧外准备再恢复场景。UI 恢复成功不代表外部 Renderer 已恢复。普通类型编译、隐藏窗口真实 GPU 回归和浏览器完整交互须分别验收。
