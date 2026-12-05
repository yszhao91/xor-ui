import init, { start_showcase, component_catalog } from './pkg/minimal.js';
import { bindFontStart } from './font_start.js';
import { mountCatalog } from './capability_nav.js';

const byId = id => document.getElementById(id), params = new URLSearchParams(location.search);
const category = params.get('gallery') || 'controls', theme = params.get('theme') || 'light';
const status = byId('status'), events = byId('events'), viewport = byId('viewport');
const originalLog = console.log.bind(console), records = [];
console.log = (...args) => {
  originalLog(...args);
  for (const value of args) {
    if (typeof value !== 'string' || !value.startsWith('XOR_UI_')) continue;
    records.push(value); if (records.length > 8) records.shift();
    events.textContent = records.join('\n\n');
    if (value.startsWith('XOR_UI_GALLERY_STATE:')) {
      try {
        const model = JSON.parse(value.slice('XOR_UI_GALLERY_STATE:'.length));
        byId('state-preview').textContent = JSON.stringify(model, null, 2);
      } catch (error) { status.textContent = `组件状态记录无效：${error}`; }
    }
    if (value.startsWith('XOR_UI_PRESENTED:') || value.startsWith('XOR_UI_GALLERY_PRESENTED:')) {
      status.textContent = '组件已呈现，可直接操作。源码与完整事件记录在下方。';
      byId('runtime-state').textContent = 'Rust / WebGPU 已呈现';
      document.documentElement.dataset.runtime = 'presented';
    }
  }
};
window.addEventListener('error', event => { status.textContent = `运行失败：${event.message}`; });
window.addEventListener('unhandledrejection', event => { status.textContent = `运行失败：${event.reason}`; });
const observer = new MutationObserver(() => {
  const canvas = document.querySelector('canvas');
  if (canvas) { viewport.append(canvas); observer.disconnect(); }
});
observer.observe(document.body, { childList: true });
byId('theme').value = theme;
byId('theme').addEventListener('change', event => {
  const query = new URLSearchParams(location.search); query.set('theme', event.target.value); location.assign(`?${query}`);
});
byId('copy-source').addEventListener('click', async () => {
  try {
    await navigator.clipboard.writeText(byId('source-code').textContent);
    status.textContent = '示例源码已复制。辅助模块见完整示例目录。';
  } catch {
    const selection = getSelection(), range = document.createRange();
    range.selectNodeContents(byId('source-code')); selection.removeAllRanges(); selection.addRange(range);
    status.textContent = '浏览器未允许复制，源码已选中，可使用系统复制快捷键。';
  }
});
try {
  if (!['light', 'dark'].includes(theme)) throw new Error('未知主题，请使用 light 或 dark。');
  document.documentElement.dataset.theme = theme;
  document.documentElement.dataset.story = category;
  if (!navigator.gpu) throw new Error('此示例需要 WebGPU，请使用支持它的浏览器和 HTTPS 或 localhost。');
  await init();
  const catalog = JSON.parse(component_catalog()), story = catalog.stories[category];
  if (!story) throw new Error('未知示例，请从能力目录选择可用的交互示例。');
  byId('title').textContent = story.title; byId('coverage').textContent = story.description;
  byId('source-code').textContent = story.source; mountCatalog(catalog, params, category);
  const fontStart = bindFontStart(byId('font'), byId('bundled-font'), status, font => {
    // DIP与画布本身一致，窄屏在宿主内滚动，避免缩小原生文字和命中坐标。
    const minimum = category === 'workbench' ? 1000 : category === 'controls' ? 720 : 640;
    const width = Math.round(Math.max(minimum, Math.min(1600, viewport.clientWidth - 2)));
    const height = category === 'basic' ? 360 : category === 'workbench' ? 800 : ['controls', 'feedback'].includes(category) ? 560 : 680;
    start_showcase(font, category, theme, width, height);
  });
  if (params.get('manual') === '1') {
    document.querySelector('.font-options').open = true;
    status.textContent = '选择示例字体或本机字体开始。';
  } else await fontStart.startBundled();
} catch (error) {
  status.textContent = `${error} 请检查浏览器支持或重新加载页面。`;
  byId('runtime-state').textContent = '尚未就绪';
}
