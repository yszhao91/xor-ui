# Rust / Web 接入合同

本库使用同一组件树、`UiRuntime`、`WinitEventAdapter`、字体整形和 wgpu 绘制。
浏览器适配处于开发验收阶段；本文提供实际入口和复验方法，不表示浏览器、所有控件或整个编辑器已验收。
本次接入代码尚待主线的 Rust / WASM 构建及真实浏览器验证。

## 原生最小示例

在包含依赖闭包的源码包根目录运行：

```powershell
cargo run -p xor-ui --example minimal
```

`examples/minimal.rs` 只用默认公开 API，没有 `experimental-api` 或 xor-app 依赖。
它创建按钮、输入框和原生窗口，展示悬停、点击、键盘编辑、选区与剪贴板。
字体由原生字体数据库提供；库不打包操作系统商业字体。
示例每帧重绘以展示光标/动画，不能用它证明生产宿主的空闲功耗优化。

独立应用可在生成的源码包内用相对路径引用 `xor-ui`：

```toml
[dependencies]
xor-ui = { path = "../xor-ui" }
winit = "0.30"
```

独立 xor-ui 仓库的 Cargo.toml 位于根目录；Xor 开发树中的位置才是 crates/xor-ui。
独立仓库通过固定 Git revision 引用公共 xor-document、xor-gpu、xor-math 和 RCMG，
本地联调导出包使用相邻仓库路径。最终应用还须按 EXPORT.md 配置同一来源的 Cargo patch；
单独复制 crate 目录不构成完整发行物。
本说明不声称 crates.io 已发布该版本。

## 组件动画与宿主重绘

`UiRuntime::tick(now)` 使用同一个 `web_time::Instant` 沿现有组件树调用
`Component::advance_animation`；默认钩子无动作。组件只推进自身，不能重复遍历子树。
返回值表示外观已改变或仍需后续帧；最终变化必须画出，停止后返回 false。
Switch 保留原 `update(delta_seconds)` 插值，原 Runtime 适配仅保存上次传入时间。
首次活动帧建立基准，不把空闲时长算入新动画；中途反向从当前位置继续。
使用 Runtime 时不要再手动调用同一 Switch 的 update，避免重复推进。

winit 宿主在 `about_to_wait` 调用
`host.tick(window, &mut runtime, web_time::Instant::now())`。
该薄桥只在 Runtime 请求时调用原 `Window::request_redraw`，不创建定时器或第二运行时。
随后在 `RedrawRequested` 完成原布局与 `runtime.render`；渲染会清除已消费的脏标记。
下一次 tick 会继续活动动画，稳定后不再请求帧。外部异步帧挂起时延后 tick/绘制，
归还后恢复同一入口；非 winit 宿主自行消费 tick 返回的 `redraw_requested`。

本次接线仅覆盖库、minimal 示例与独立 UI/Renderer 消费者；没有接 tick 的其它宿主
不会自动获得动画，不能宣称 Xor App 全部窗口已迁移。minimal 为既有光标演示仍持续
请求重绘，不能据此证明空闲功耗；事件驱动消费者只由上述结果继续动画。
新增 Switch Runtime/Shape 与浏览器把手像素验收在主线执行前均为待验。

## 浏览器最小示例

使用 `wasm32-unknown-unknown`、WebGPU、HTTPS 或 localhost。
工具链安装由宿主负责；`wasm-bindgen` CLI 版本须与所用 lockfile 的 `wasm-bindgen` 一致。
先安装 target 和 CLI，再在源码包根目录执行；本仓库开发须先通过原构建空间准入。

```powershell
cargo build -p xor-ui --example minimal --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/debug/examples/minimal.wasm --target web --out-dir examples/minimal/pkg
python -m http.server 8080 --directory examples/minimal
```

以上命令在独立 xor-ui 仓库根执行；在 Xor 开发树运行时，示例目录前加 crates/xor-ui/。
若发行包或工作区配置了其他 target-directory，第二条命令使用实际输出路径，不能另建重复缓存。
访问 `http://localhost:8080`，选取有使用权限的 `.ttf` / `.otf` 字体。
包含中文的示例需字体覆盖中文；缺字不能当作排版成功。
字体通过 File API 在本页内读取，不上传，也不读取本机任意路径。

浏览器入口是 `start(font_bytes)`：先 `FontSystem::install_shared_font_data`，再创建控件，
最后通过 `EventLoopExtWebSys::spawn_app` 启动事件循环。
`WgpuBackend::new_async` 等待真实适配器、设备和错误作用域；Web 不提供会阻塞 JS 的同步构造。
原生 `new` 只同步等待同一初始化正文。恢复入口同理为 `recover_device_slot_async`。
不得把浏览器回调、异步权限或 WebGPU 请求放进 `pollster::block_on`。

### 异步设备恢复与取消

宿主为同一组 backend / render_context 槽长期保存一个 `WgpuDeviceRecoveryState::default()`，
调用 `WgpuBackend::recover_device_slot_async(window, backend, render_context, &mut recovery, retire_external).await`。
首次真实设备失效时，事务先保存首故障，再退休外部 GPU Owner 并清空旧槽；
若等待新设备或 UI 验证时取消 Future，或候选重建失败，状态仍保留该首故障。
可通过 `recovery.pending_loss()` 查看，并传入同一状态再次调用恢复；重试不会重复执行退休回调。
只有候选 backend 与 UI context 完整发布后才清状态，作者 CPU 数据不由此事务替换。

恢复期间不得丢弃状态、换用另一组槽或自行往旧槽填入设备。
`Ok(None)` 仅表示没有已知失效：包括健康设备，以及没有 pending 的初始空槽；
它不是“空槽已经恢复”。初始空槽使用 `new_async`，不能伪造一次设备丢失来初始化。
原生同步 `recover_device_slot` 签名不变，内部等待同一正文并使用局部状态；
原生调用失败后仍由既有宿主退出路径处理，不能以新局部状态对空槽盲目重试。
CPU 取消回归验证事务顺序，不替代浏览器真实 device loss / Surface 重建验收。

## 宿主边界

- 字体：`from_font_data` 可创建独立字体服务；默认 UI 测量/绘制由
  `install_shared_font_data` 安装到原线程共享 Owner。必须在首次使用前安装，已初始化后拒绝替换。
  空/无效字体显式报错，不能悄悄回退为估算字宽。
- 时钟：运行时、输入历史/多击、提示消息等使用 `web-time`。原生仍是 `std::time` 类型；
  浏览器使用同一上游的 Performance/Date 实现，没有第二个定时器。
- 剪贴板：原生使用 arboard，浏览器使用 Navigator Clipboard。Web 宿主设置
  `WinitRuntimeHost::set_clipboard_wakeup` 唤醒事件循环，再调用 `synchronize` 回送原粘贴事件。
  读写串行，返回前焦点改变则丢弃旧粘贴请求。浏览器要求安全上下文、用户手势及相应授权；
  拒绝会记录浏览器错误，不能以成功提示替代。
- Canvas：winit canvas 不添加 border、padding 或 CSS transform，以免 DOM 与逻辑坐标不一致。
  DPR/窗口事件经过原适配器，大小变动同步到同一后端。
- 系统终端、任意文件系统、本机进程、原生窗口边框均不是 Web 权限；需要应用明确提供网络/文件选择适配。
  这不影响组件本身的公开性，不能用隐藏编辑组件代替适配。

## 验收仍需完成

1. 原生默认 API 示例和字体合同测试、严格检查。
2. WASM 目标的完整依赖闭包和最小示例构建。
3. 真实浏览器 GPU 初始化、首次呈现、缩放、点击、文本/选区、剪贴板授权和拒绝、错误显示。
4. 浏览器中文 IME、候选窗、无障碍、设备丢失恢复和长时间运行。
   winit 的 Web 平台不能自动等同于桌面 IME；需要真实测试，必要时在原宿主增加 DOM 输入桥。
5. 从独立源码包而非 Xor 工作区运行同样步骤。

参考（查询日期 2026-12-02）：[winit Web 0.30.13](https://docs.rs/winit/0.30.13/winit/platform/web/)、
[web-time 1.1.0](https://docs.rs/web-time/1.1.0/web_time/)、
[WebGPU 安全上下文](https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API)、
[Clipboard API](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API)。
