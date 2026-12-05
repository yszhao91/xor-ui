# xor-ui

[中文](README.md) · [English](README.en.md)

面向 Rust 工具、编辑器和游戏的保留式 UI 库。组件树、布局、输入、文本整形、工作台和 wgpu 呈现共享一套运行时；应用保留业务数据、命令、文档与历史的所有权。

[源码：yszhao91/xor-ui](https://github.com/yszhao91/xor-ui) · [Rust/Web 接入细节](docs/RUST_WEB_INTEGRATION.md) · [第三方声明](THIRD_PARTY_NOTICES.md)

**当前为 0.2 alpha，Rust/WASM 开源接入按具体路径验收。** 源码、编译和真实浏览器交互分别记录；没有宣称 crates.io 已发布或 API 达到稳定生产承诺。在线地址为 [yszhao91.github.io/xor-ui/](https://yszhao91.github.io/xor-ui/)，各提交的构建和部署结果见仓库 Actions。

## 能力目录与架构

在线组件实验室由Rust内置注册表生成九个功能域，支持检索、源码、实际状态和浅/深主题。注册条目明确区分控件与基础设施、有交互示例与仅有API；不会把登记数量当作生产完成度。除基础控件外，专业工作台组合展示原Dock、层级、资源与Inspector的衔接；其中2D示意视口和仅记录的宿主命令都有标注。原生用`cargo run --example minimal -- --catalog`可读取同一目录，详见[完整演示说明](examples/minimal/README.md)。

| 层次 | 当前入口 | 宿主责任 |
| --- | --- | --- |
| 组件 | Button、Input、Checkbox、Slider、Tree、Table、Tabs、Menu 等根导出 | 提供真实数据、命令和可用状态 |
| 布局与反馈 | LayoutContainer、FlexBox、ScrollView、Tooltip、Modal 等 | 应用布局、交互策略与无障碍验收 |
| 运行时 | `UiRuntime`、`WinitEventAdapter`、`WinitRuntimeHost` | 事件循环、重绘、DPI 与窗口生命周期 |
| 编辑器组件 | `EditorWorkbench`、Inspector、Canvas | 文档作者、领域编辑器、撤销与资产归应用 |
| 呈现 | `WgpuBackend`、`UIRenderContext`、共享帧目标 | 单一设备来源、外部渲染接线、恢复与资源释放 |
| 字体/剪贴板 | `FontSystem`、原生与 Web 平台适配 | 字体字节许可、浏览器授权、输入法验证 |

受支持入口在 crate 根和 `prelude`。更宽内部路径由 `experimental-api` 显式开启，在 0.x 期间可能调整；不要将内部模块当长期稳定接口。

## 安装和目录

2026-12-05本地有限验证：库1332项通过、22项原ignored保留；公开目录2合同及示例目录1合同通过。真实Chrome最终六组入口通过键鼠/状态/图像检查，包含层级选择→Inspector；九域44登记中23项有示例映射，其余21项明确保留为API入口。390px窄视口保持Canvas DIP并内部滚动。工作台画布为2D示意，命令只记录；未由此认证完整3D编辑器、全控件状态、Web IME、无障碍或生产性能。

需要 Rust 1.94 或以上、wgpu 29、winit 0.30。下文默认从**独立 xor-ui 仓库根目录**执行：

原生Linux构建参考CI的Ubuntu 24.04依赖；Noto字体用于原生多语言字体路径。其他发行版需相应开发库、字体及可用的图形驱动：

```sh
sudo apt-get install -y libfontconfig1-dev libwayland-dev libxkbcommon-dev fonts-noto-core fonts-noto-cjk fonts-noto-color-emoji
```

| 内容 | 独立仓库 | Xor 开发树 |
| --- | --- | --- |
| package / README | 仓库根 | `crates/xor-ui/` |
| 最小宿主 | `examples/minimal.rs`、`examples/minimal/` | `crates/xor-ui/examples/minimal*` |
| UI + Renderer 独立消费者 | `examples/oss-ui-render-rust/` | Xor 根的 `examples/oss-ui-render-rust/` |

完整导出包含 manifest、公开资源和依赖记录。只复制此 crate 目录不构成发行包。在相邻应用中可用：

```toml
[dependencies]
xor-ui = { path = "../xor-ui" }
```

Git 分发验收后可换成 `git = "https://github.com/yszhao91/xor-ui"` 并固定已验证 `rev`。导出依赖中的公共 `xor-gpu`、`xor-document`、`xor-math` 等统一来自 **xor-render 仓库的同一 revision**，算法来自同一 RCMG revision。

最终应用必须把发行包 `EXPORT.md` 中的 `[patch.crates-io]` 完整复制到**应用根 Cargo.toml**，包含 `naga`、`naga_oil`、`winit` 的同源固定 revision。依赖库自己的 patch 不会传递；只写 `xor-ui` 依赖并不能替代此步骤。UI、Renderer、直接使用的 xor-gpu 不得混用 path/Git 不同来源，否则会产生不同的公共类型。完整接线清单见独立消费者，不能自行拼装一套来源 token。

## Rust 最小组件与窗口

以下函数只使用默认公共接口，创建组件并交给运行时；窗口/输入/绘制完整装配在示例中：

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

```powershell
cargo run -p xor-ui --example minimal
cargo test -p xor-ui --lib
cargo doc -p xor-ui --no-deps --open
```

[最小示例](examples/minimal/README.md)原生默认保留按钮与输入框，另有controls、data、layout、feedback、workbench五组，例如 `cargo run -p xor-ui --example minimal -- workbench dark`。原生字体来自系统，未打包商业字体。示例持续重绘，不能据此证明空闲功耗已经优化。

## WASM：Rust 宿主与 JS 启动

Rust 中继续使用同一组件和运行时，浏览器通过 `WgpuBackend::new_async` 初始化 GPU。原生 `new` 同步等待同一实现；Web 使用异步入口，不允许在事件循环中 `pollster::block_on`。

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.118 --locked
cargo build -p xor-ui --example minimal --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/debug/examples/minimal.wasm --target web --out-dir examples/minimal/pkg
python -m http.server 8080 --directory examples/minimal
```

CLI 版本以当前 lock 为准，本候选使用 0.2.118；自定义 target 用实际路径。在 Xor 根运行时，最后两行的示例目录改成 `crates/xor-ui/examples/minimal`。浏览器访问 localhost；远端使用 HTTPS，需要可用 WebGPU，无 WebGL 自动回退。

页面默认自动加载同站点3.28 MiB的开源`Xor UI Demo Sans`并进入controls；`?manual=1`保留自选字体入口。随例字体是官方Noto Sans CJK SC 2.004的改名子集，按SIL OFL 1.1分发，覆盖ASCII、Latin-1、GB2312与当前演示文字，不是完整CJK字库。来源、哈希和完整许可见[字体记录](examples/minimal/assets/FONT-PROVENANCE.md)。

自行接入字体字节时，以 **示例导出** 而非全库 JS 组件绑定启动：

```javascript
import init, { start } from "./pkg/minimal.js";
await init();
const input = document.querySelector('input[type="file"]');
input.addEventListener("change", async () => {
  const file = input.files?.[0];
  if (!file) return;
  start(new Uint8Array(await file.arrayBuffer()));
});
```

`start` 先安装字体，再创建 UI 并启动原事件循环。应只启动一次；GPU 初始化完成和失败由原宿主报告，函数返回不代表首帧已呈现。示例的两个字体入口共享一次启动闸门，读取中同时禁用；已调用 Rust 后必须刷新页面才能换字体。自选字体只在页面本地读取，不上传；中文示例须选含中文字形的字体。**没有通用 JS `new Button()` 绑定**，组件逻辑仍由 Rust 编写。

六个入口使用同一个宿主，页面query和原生首参数选择同名组；浏览器导航重载后自动加载开源字体。JS可用`start_showcase(bytes, "controls", "dark", 720, 560)`显式指定主题与DIP尺寸，或保留原`start(bytes)`/`start_gallery(bytes, "controls")`；每页只启动一次。

| 入口 | 已接入的展示内容 | 本页没有证明的能力 |
| --- | --- | --- |
| 默认 / `?gallery=basic` | Button 点击、Input 编辑/选区/剪贴板 | 中文 IME、所有平台剪贴板授权 |
| `?gallery=controls` | Button、Input、Checkbox、RadioGroup、Switch、Slider、Select，含禁用状态 | 组件全集与所有组合状态 |
| `?gallery=data` | Tree 展开/选择、20 项 List 滚动/选择、12 行 Table 排序/选择/分页 | 实际文件系统、资产导入、大数据性能 |
| `?gallery=layout` | Tabs、Card、Flex 按钮组、ScrollView 与窗口布局 | 完整工作台停靠、多窗口、领域编辑器 |
| `?gallery=feedback` | Menu 命令反馈、Tooltip、Alert、Modal 确认/取消/Escape/拖动 | 真实保存操作、Drawer/Popover 与复杂嵌套浮层 |

另有 `?async-frame=1`，可与 gallery 参数组合，专门在外部绘制回调中跨一次真实 `setTimeout(0)`，再验证异步呈现与后续同步帧。2026-12-02 本地 Chrome 158 实际记录如下；未列出的控件路径不因所属分组通过而自动算通过。

| 记录 | 实际已验收内容 | 尚未关闭的范围 |
| --- | --- | --- |
| data r2 | 真实出图，Tree/List/Table 选择与原模型变化 | 排序、分页、滚动的完整交互专项 |
| layout r2 | 真实出图，Tab 切换与工具按钮反馈 | 窗口/DPI 组合、完整滚动与停靠 |
| feedback r2 | 真实出图，Modal 打开/关闭、Alert 关闭 | Menu/Tooltip 与 Modal 全部操作组合 |
| async r4 | 跨 setTimeout 恢复、异步呈现、后续同步帧、按钮回调 1 次，输入 `XorWeb_123` 后删除为 `XorWeb_12` | 全 Renderer 同帧场景、恢复与长期运行 |
| controls r4 | 按钮计数 0→1、输入 `Gallery_123`、Checkbox 切换且禁用项不变、Switch false→true、Slider 35→80、Select 打开及 Escape 关闭 | RadioGroup 切换、Select 选项更改、滑动条拖动与键盘操作、组件全集及全部组合状态 |

Switch 原生专项 5 项通过（0 失败、0 忽略），包含真实 `Down→Move→Click/Up`、移出释放、Leave 取消及 disabled/loading 拒绝；修复保留按压中的移动状态，随后 controls r4 在原浏览器路径复验通过。`ui-gallery-controls-r3` 的原失败记录保留，不以删除失败原件替代修复。

上表历史验收使用本机 `msyh.ttc` 经文件选择读取，只在页面本地使用，不随库或站点分发。随后 `ui-bundled-font-basic-r1`、`ui-bundled-font-controls-r1` 已用随例开源字体通过同一 Chrome 的基础按钮/输入删除与上表 controls 指定操作；同源字体响应为 3,434,120 字节，哈希与来源记录一致，重复点击后仍只有一次字体请求、一个 Canvas 和一个 GPU Device。实际截图中的中文字形可见；这不扩大控件验收范围。

**Web 中文 IME 的组合输入/候选窗尚未接通**，英文输入与中文字形显示通过不代表中文输入可用。原始记录在 Xor 的 `process/reviews/evidence/open-source-2026-12-02/` 对应 `ui-gallery-*-r2`、`ui-gallery-controls-r4`、`ui-browser-async-r4`、上述 `ui-bundled-font-*-r1` 目录及 `ui-switch-native.log`。完整复验步骤见示例 README。

## 与 xor-render 同帧协作

唯一宿主拥有窗口、Surface 和提交。先通过 backend 的 `gpu_context()`、`surface_format()`、`sample_count()` 创建 Renderer，然后长期复用；设备来源必须是真实同一个 `Arc<GpuContext>`。

- 纯同步外部编码使用 `render_with_external_typed`，同步入口不使用阻塞器。
- 需要异步 PSO/错误作用域等待时使用 `render_with_external_typed_async`，回调为 `async |target| { ... }`；目标按值借用，不要求 `Send`。
- 离屏准备使用 `prepare_with_external_typed_async`；`PreparedOffscreen` 不等于窗口呈现。
- 外部只能向目标编码，不能另行 submit/present。取消丢弃整帧，参与者不发布历史。同步入口已取得的健康 Surface 沿原清屏路径归还；异步入口在所有平台等待时只持有自有纹理，成功后才取得当前 Surface，经共享 GPU 全屏绘制后统一提交、呈现，不要求 Surface 的 `COPY_DST`。
- await 期间排队 resize/redraw，不能跨 await 持有会被事件回调再次借用的 `RefCell` 借用。

独立仓库消费者说明位于 `examples/oss-ui-render-rust/README.md`；Xor 源码树从根目录找到同名路径。示例已有帧外 Renderer 准备、同帧场景/UI 编码与原生窗口宿主，独立 manifest 已编译并初始化；真实呈现与按钮交互仍在验收，不能把 READY 标记当作出图。Web 目前仅提供可编译的 Rust 接线，尚无组合页面。

设备恢复长期保存 `WgpuDeviceRecoveryState`，调用 `recover_device_slot_async`。取消后保留真实首故障，成功替换 backend/context 后重建外部 GPU 资源；旧 Arc 不会自行恢复。详见 [异步恢复合同](docs/RUST_WEB_INTEGRATION.md#异步设备恢复与取消)。

原生故障注入发现 wgpu 29 在已失效设备上丢弃仍持有的 SurfaceTexture 会 panic；修复将同一延后取帧路径扩到原生 async。**`ui-native-async-frame-r3.log` 已按原输入通过 1 项实际 GPU 专项（0 失败/忽略）**，覆盖取消、外部错误、后续呈现及 await 中真实设备销毁。r1 原失败及 r2 测试预置未提交的失败均保留；测试现在先独立提交并读回基线，没有给产品取消路径增加提交。该修复解决持 Surface 跨 await 的失效窗口，不宣称同步已取帧后的任意设备竞态都已关闭。

同日默认 UI 全库测试为 **1,328 通过、22 忽略、0 失败**（`ui-native-lib-final.log`）；GPU/UI 的 lib 与 examples 严格 Clippy 已通过（`gpu-ui-strict-final-r2.log`）。22 项忽略没有计为通过；上述原生异步专项是单独显式执行的结果。完整 Renderer 同帧组合与跨平台验收仍独立进行，后续新增修复须分别复验。

## 平台、演示和验证边界

| 目标 | 当前范围与限制 |
| --- | --- |
| Windows / Linux / macOS | 原生窗口与 wgpu 路径；各操作系统和 GPU 须分别验收 |
| Rust → WASM | 相同 UI/绘制正文；编译不代表浏览器交互已经完整 |
| 浏览器 | WebGPU、安全上下文、字体输入；剪贴板需要用户手势和权限 |
| 原生系统能力 | PowerShell、子进程、任意本地路径、桌面窗口边框不会自动成为浏览器能力 |
| 输入和可访问性 | Web 中文 IME 组合输入/候选窗尚未接通；屏幕阅读器、移动触摸和长时间恢复仍须专项验证 |

Pages首页进入能力目录与六个示例入口；组件全集和真实3D的UI/Renderer组合仍按实际验收补齐，不预先标记完成。普通CI编译、隐藏窗口GPU验收、浏览器操作和图像质量分别报告。`visual-test-support`仅开启现有离屏验收接口。

## 构建、预览和部署 Pages

以下在**独立 xor-ui 仓库根**执行。先按前文生成真实 `examples/minimal/pkg/minimal.js` 和 `minimal_bg.wasm`，再准备 API 文档：

```powershell
cargo doc --no-deps -p xor-ui
python scripts/build_site.py --output _site
python -m http.server 8080 --directory _site
```

导出器提供 `scripts/build_site.py`、`site.json` 及工作流；Xor 根不是此命令的独立站点目录。脚本**不运行 Cargo 或 wasm-bindgen**，需要上述 `pkg` 和实际 `target/doc/xor_ui/index.html`。输出目录必须尚不存在；重复构建可使用 `_site-next` 并修改预览目录。访问 `http://localhost:8080/`，从 `demos/` 进入各组，API 在 `api/xor_ui/`。示例的 `assets/` 应同时分发字体、OFL、版权与来源记录；不分发用户自选字体或 Windows 系统字体。上述本地源目录验收不代替生成站点及公网部署核验。

独立仓库 `.github/workflows/pages.yml` 在默认分支 push 或默认分支手动运行时，先构建真实 WASM/API/站点，成功后部署；PR 只构建，不部署。管理员须在 **Settings → Pages → Source** 选择 **GitHub Actions**。每次部署状态可在仓库 Actions 核对，组件行为和真实浏览器交互独立验收。

已有有限控件验收不覆盖组件全集或尚未接通的 Web IME。新增设备、功能或公开版本的范围按其实际结果核对。

贡献请提供 commit、平台/GPU/浏览器版本、最小组件树、复现输入顺序与原错误。修复应复用原运行时与绘制 Owner，补真实交互或 GPU 回归；不要引入第二套 UI。运行受影响测试、格式检查与严格 Clippy 后提交。MIT 许可见 [LICENSE](LICENSE)；图标、字体和第三方代码另见 [声明](THIRD_PARTY_NOTICES.md)。
在 Xor 开发树执行构建前，先使用原 `scripts/prepare-build-storage.ps1` 对实际 target 做空间准入，保持 `CARGO_INCREMENTAL=0`，复用主线构建目录；不要为每个示例另建缓存。独立发行物的验证与 Xor 工作区验证分别记录。
