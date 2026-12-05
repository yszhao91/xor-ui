// 只适配字体来源，两个入口最终进入同一次 Rust/Winit 启动。
export function bindFontStart(input, button, status, launchRust) {
  let state = 'ready';
  const disable = value => { input.disabled = value; button.disabled = value; };
  async function launch(load, source) {
    if (state !== 'ready') return;
    state = 'loading';
    disable(true);
    try {
      const font = new Uint8Array(await load());
      if (font.length === 0) throw new Error('字体文件为空');
      // 从此刻开始，即使 Rust 抛错也不重新启动；字体所有者和事件循环只能初始化一次。
      state = 'attempted';
      status.textContent = '字体已读入，正在请求异步 GPU 初始化，等待真实首帧…';
      console.log(`XOR_UI_FONT_SOURCE:${source}`);
      launchRust(font);
    } catch (error) {
      if (state === 'loading') {
        state = 'ready';
        disable(false);
        status.textContent = `字体读取失败：${error}。可重试或选择本机字体。`;
      } else {
        status.textContent = `启动失败：${error}。请刷新页面重试。`;
      }
    }
  }
  const startBundled = () => launch(async () => {
    const response = await fetch(new URL('./assets/xor-ui-demo-sans.otf', import.meta.url));
    if (!response.ok) throw new Error(`示例字体 HTTP ${response.status}`);
    const bytes = await response.arrayBuffer();
    if (bytes.byteLength >= 5 * 1024 * 1024) throw new Error('示例字体超过声明的 5 MiB 预算');
    return bytes;
  }, 'bundled:Xor UI Demo Sans');
  button.addEventListener('click', startBundled);
  input.addEventListener('change', () => {
    const file = input.files?.[0];
    if (file) void launch(() => file.arrayBuffer(), 'local-file');
  });
  disable(false);
  return { startBundled };
}
