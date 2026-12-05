# xor-ui 最小 Rust / WebGPU 宿主

入口 [minimal.rs](../minimal.rs)和 [app.rs](app.rs)使用同一 `UiRuntime`、事件适配、字体和 `WgpuBackend`。只有窗口/浏览器启动边界不同，不创建第二套 UI。

原生无参数保留最小按钮/输入示例；浏览器默认展示controls，另有data/layout/feedback/workbench及basic入口。均读取原组件模型，不把鼠标坐标当成交互成功。它持续重绘，不证明生产空闲功耗已优化。历史Chrome交互与异步帧结果见后文；本轮目录/工作台/主题的结果另记，不能沿用旧快照证明新代码通过。

后续目视发现旧 controls 图中 Switch 虽已切换值、轨道变蓝，把手仍在左侧；旧状态断言没有覆盖该动画缺陷。当前已接原 Runtime 动画钩子和 `WinitRuntimeHost::tick`，新增的 Runtime/真实 Shape 顶点回归连同原 Switch 合同 **7 项通过**。`ui-switch-animation-browser-r1` 已在 Chrome 158 用内置开源字体验证左→右→左→右的实际像素及原组件值，最终截图也确认开启时把手在右侧；其余原 controls 指定操作仍通过。`ui-switch-animation-async-browser-r1` 同时通过真实 setTimeout 恢复、异步/后续帧呈现、按钮与英文输入删除，无页面或 GPU 错误；这些是独立新证据，不沿用旧状态断言充当动画通过。打包版本、制品时间与哈希见 `ui-switch-animation-bindgen-r1.log`；本机验证不代表其它平台或 Xor App 全部宿主已迁移。

## 原生运行

从**独立 xor-ui 仓库根**或 **Xor 根**：

```powershell
cargo run -p xor-ui --example minimal
cargo run -p xor-ui --example minimal -- controls
```

需要 Rust 1.94+、受支持的 GPU/驱动及系统字体。原生字体数据库按系统环境加载；字体缺失、GPU 初始化失败须报告，不能跳过后宣称通过。

宿主在 `about_to_wait` 通过 `host.tick(window, &mut runtime, now)` 推进原组件动画并安排需要的重绘。Switch 首次活动帧不消费空闲 delta，反向沿当前位置回走；动画最终帧后停止请求。示例仍保留持续重绘以展示其它光标/反馈，生产事件驱动宿主须消费原 tick 输出；异步帧挂起时延后推进。完整合同见 [动画与重绘](../../docs/RUST_WEB_INTEGRATION.md#组件动画与宿主重绘)，不代表 Xor App 全部宿主已迁移。

## WASM 构建

从**独立 xor-ui 仓库根**：

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.118 --locked
cargo build -p xor-ui --example minimal --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/debug/examples/minimal.wasm --target web --out-dir examples/minimal/pkg
python -m http.server 8080 --directory examples/minimal
```

从 **Xor 根**运行时，两处示例目录改为 `crates/xor-ui/examples/minimal`。如果使用自定义 target，读取实际输出路径；Xor 内先通过原空间准入，保持 `CARGO_INCREMENTAL=0`。CLI 必须与 lock 中的 wasm-bindgen 精确匹配，本候选为 0.2.118。

打开localhost会自动加载随例分发的开源`Xor UI Demo Sans` OTF子集并启动，默认展示输入组件。`?manual=1`保留手动选字体入口，`?gallery=basic`显示最小接入。字体来自官方Noto Sans CJK SC 2.004，保留ASCII、Latin-1、GB2312与原示例文字，不是完整CJK字库；派生字体已改名，按SIL OFL 1.1分发，见[来源与字形清单](assets/FONT-PROVENANCE.md)。下方旧浏览器回执属于各自快照，新目录、工作台和主题需按本轮回执另验，不能沿用旧记录充当通过。

也可选择有许可的 TTF/OTF/TTC 字体，中文示例须含中文字形；自选字体通过 File API 只在此页内读取，不上传或随包分发。两个入口共用一次启动闸门：读取中同时禁用，只有尚未调用 Rust 的读取失败可重试；一旦调用原 `start/start_gallery`，成功或失败都必须刷新后才能换字体，不能重新启动 Winit。切换分类会重新加载页面。

不能直接 `file://` 打开；远端需 HTTPS 和可用 WebGPU，无 WebGL 回退。下文旧实测使用本机 `msyh.ttc`，它不随库或站点分发；新增内置字体记录独立列出。中文字形显示不代表中文 IME 输入可用。

## 目录、示例与覆盖边界

左侧九个功能域由`ComponentRegistry::with_builtins()`直接投影，支持按组件名/域检索；已接示例与仅有API的条目分开标记。44条注册记录包含基础设施，不能称为44个已完整验收的控件。未接示例的能力仍保留可查，不用无关演示伪装覆盖。可在无图形环境执行`cargo run -p xor-ui --example minimal -- --catalog`读取同一JSON。

页面提供原Rust装配源码、实际组件值、浅/深主题（`?theme=dark`），不以DOM重画控件。浏览器的中文IME、原生无障碍映射与生产大数据性能仍需单独验收。

| 原生参数 / Web query | 可操作内容 | 明确未覆盖 |
| --- | --- | --- |
| 无参数 / `?gallery=basic` | 原 Button、Input；点击、文本、选区、复制粘贴 | 浏览器中文 IME 候选窗；无query默认是controls |
| `controls` / `?gallery=controls` | Button 点击计数、Input、Checkbox/禁用态、RadioGroup、Switch、Slider、Select/禁用选项 | 全组件与全部组合状态 |
| `data` / `?gallery=data` | Tree 展开与选择；List 20 项滚动/选择；Table 12 行排序、选择、每页 4 行 | 真实文件 IO、资产导入与大数据规模 |
| `layout` / `?gallery=layout` | Tabs 激活面板、Card、Flex 工具组、ScrollView、缩放布局 | 工作台停靠、多窗口、Canvas 场景 |
| `feedback` / `?gallery=feedback` | Menu 反馈、Tooltip、可关闭 Alert、Modal 确认/取消/Escape/标题拖动 | 真实文件保存、Drawer/Popover、复杂浮层组合 |
| `workbench` / `?gallery=workbench` | 原EditorWorkbench的Dock、层级、资源与Inspector组合；读取真实选择与宿主命令意图 | 视口是明确标注的2D示意；不实际存盘、不执行App/终端命令、不证明三维渲染 |

页面导航切组重新加载并自动用示例字体启动；手动模式仍需选择。原生接受表中的五个组名，未知名称返回错误；第二参数可设`dark`。菜单命令记录动作，不实际写文件。操作后核对原模型和画面，不能仅看页面入口存在。

## JS 启动合同

```javascript
import init, { start } from "./pkg/minimal.js";
await init();
// file 来自页面 <input type="file">，不是任意系统路径。
const file = document.querySelector('input[type="file"]').files[0];
start(new Uint8Array(await file.arrayBuffer()));
```

`start` 先安装字体，再创建控件并启动原事件循环，只调用一次。它是本示例的有限绑定，UI 全部组件没有自动导出为 JS 类。调用返回不代表异步 GPU 初始化或首帧呈现已完成；观察页面与控制台原宿主报告。

选择某一组时，使用下面的替代调用，不要再调用 `start`：

```javascript
import init, { start_gallery } from "./pkg/minimal.js";
await init();
const file = document.querySelector('input[type="file"]').files[0];
start_gallery(new Uint8Array(await file.arrayBuffer()), "controls");
```

## 跨浏览器事件回合的异步帧专项

打开 `?async-frame=1`，或 `?gallery=controls&async-frame=1`。同一 UI 外部绘制回调等待真实 `setTimeout(0)`，不是已经 Ready 的 Promise。宿主在等待时移出 backend/context，阻止重入；归还时合并当前尺寸/DPI，再继续原同步帧。

控制台应依次出现 `XOR_UI_ASYNC_TASK_RESUMED:setTimeout`、`XOR_UI_ASYNC_PRESENTED:setTimeout`、`XOR_UI_ASYNC_FOLLOWUP_PRESENTED`。第一条只证明计时器恢复，后两条分别要求真实 `Presented`。还须核对画面可见、后续交互有效、没有 GPU validation/页面异常；日志标记本身不是完整验收。这一专项只验证共享帧生命周期，不证明已经组合了完整 Renderer 场景。

该路径现使用自有颜色目标跨 await，完成后才取得当前 Surface，通过共享 `xor-gpu::GpuTextureBlit` 全屏绘制传递颜色，随后一次共同 submit/present。它只要求 Surface 的 `RENDER_ATTACHMENT`，不是原失败的 `COPY_DST` 方案。取消前未取得短命 Surface，不提交半帧。同一路径也用于原生 async，原设备失效注入已在 r3 通过；不宣称同步已取帧后的所有设备竞态均关闭。

## 最新本地实测（2026-12-02）

环境为 Windows / Chrome 158.0.8127.37、DPR 1；旧记录选择本机字体，`ui-bundled-font-*-r1` 使用随例开源字体。下列记录不覆盖其它平台或浏览器。

| 原始记录目录 | 已核对操作/结果 | 不由此次结果证明 |
| --- | --- | --- |
| `ui-gallery-data-r2` | 页面出图；Tree 选中项目、List 选中资源、Table 选中行 | 排序、分页、滚动的完整操作 |
| `ui-gallery-layout-r2` | 页面出图；Tab 切到材质、工具按钮触发 | 全部尺寸/DPI 与滚动组合 |
| `ui-gallery-feedback-r2` | 页面出图；Modal 打开/关闭、Alert 关闭 | 所有菜单、Tooltip、拖动和模态输入组合 |
| `ui-browser-async-r4` | setTimeout 恢复及两次实际呈现、按钮回调 1 次、输入 `XorWeb_123` 后删除为 `XorWeb_12` | 完整 Renderer 同帧场景、中文 IME、剪贴板授权 |
| `ui-gallery-controls-r4` | 按钮计数 0→1；输入 `Gallery_123`；Checkbox 切换、禁用项不变；Switch false→true；Slider 点击后 35→80；Select 打开、Escape 关闭 | RadioGroup 切换、Select 选项更改、Slider 拖动/键盘、全部组件与组合状态 |
| `ui-bundled-font-basic-r1` | 一键同源加载开源字体、真实出图、按钮回调 1 次，输入 `XorWeb_123` 后删除为 `XorWeb_12`；重复点击不重启 | 字体网络错误重试、中文 IME、其它浏览器 |
| `ui-bundled-font-controls-r1` | 同一开源字体显示中文字形，并通过 controls r4 所列全部指定操作；重复点击后仍 1 Canvas / 1 Device | 其余 gallery 的新字体专项、controls 表中未覆盖操作 |
| `ui-native-async-frame-r3.log` | 原生真实 GPU 1 项通过：取消/外部错误不执行候选、后续呈现、await 中 device.destroy 保留原失效 | 同步已取帧后的全部设备竞态、完整 Renderer 组合 |

Switch 原生 `ui-switch-native.log` 实际为 5 项通过、0 失败、0 忽略：保留原坐标/绘制用例，新增按下后移动再 Click/Up、移出释放/Leave 取消、disabled/loading 拒绝与旧按压不复活。随后 controls r4 在真实浏览器中确认同一路径已修复。controls r3 原始失败仍保留。

两份内置字体记录均核验同源 HTTP 200、3,434,120 字节、SHA-256 与 `font-provenance.json` 一致、一次来源日志及一次字体请求；禁止重复启动后仍通过后续组件操作。Xor 开发树可用原 runner 复验：`node scripts/oss_release/browser_check.mjs --only ui --font bundled --serve --port 8800 --output <新证据目录>`；控件组另加 `--ui "/crates/xor-ui/examples/minimal/index.html?gallery=controls"`，不覆盖旧证据。

上述原件在 Xor 的 `process/reviews/evidence/open-source-2026-12-02/`，浏览器目录保留 `browser-check.json` 和图像。原生 async 的 r1/r2 失败原件保留；r3 先独立提交并读回测试基线，原取消与真实设备销毁断言未放宽。默认 UI 全库为 **1,328 通过、22 忽略、0 失败**；22 项忽略不计通过，原生 async 是单独显式执行的专项。共享 `xor-gpu` 原生 23 项（含原 ignored GPU 合同）也已全过，其中 3×2 Unorm/sRGB blit 像素已核对；它不能代替本页其它控件测试。严格 Clippy 尚待主线结果。

## 验收与在线发布

- 页面须出现实际 Rust 绘制的按钮和输入框，空 Canvas 或加载提示不算成功。
- 分别核对点击、文本变化、选区、缩放/DPR、剪贴板授权和拒绝。
- **Web 中文 IME 组合输入和候选窗尚未接通**；当前英文键盘输入/删除通过不能算中文输入支持。无障碍、设备丢失恢复与长时间运行仍需独立专项。
- 浏览器剪贴板依赖安全上下文、用户手势和权限；字体启动错误与 GPU 错误保持可见。

计划由 [xor-ui Pages 首页](https://yszhao91.github.io/xor-ui/)链接构建后的 `demos/`；例如 `demos/?gallery=data` 或 `demos/?async-frame=1`。独立仓库先生成真实 `pkg`，执行 `cargo doc --no-deps -p xor-ui`，然后 `python scripts/build_site.py --output _site` 和 `python -m http.server 8080 --directory _site`。组装脚本不运行 Cargo，要求真实 `target/doc/xor_ui/index.html`，输出目录必须尚不存在。分发 `assets/` 时须同时保留 OTF、OFL、版权与来源文件；不能只复制字体二进制而去掉许可。

默认分支`.github/workflows/pages.yml`成功后部署，PR只构建；Pages Source使用GitHub Actions。站点已在2026-12-04完成公开部署与有限浏览器验证；本轮新目录和组合示例仍须以对应提交的CI/制品/公网回执另验，不能让旧部署替新代码背书。`pkg`为可重建制品，源码、构建和实际交互分开确认。详细边界见[Rust/Web接入](../../docs/RUST_WEB_INTEGRATION.md)。
