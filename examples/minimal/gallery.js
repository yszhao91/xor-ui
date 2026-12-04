import init, { start, start_gallery } from './pkg/minimal.js';
import { bindFontStart } from './font_start.js';

const pages = {
  basic: ['基础验收', '两个真实控件：按钮与文本输入。保留点击、输入、呈现记录，可用鼠标和键盘核验。', '本页仍是原基础验收入口；不会因为新增演示组改变输入位置及日志合同。'],
  controls: ['输入与选择', 'Button、Input、Checkbox、RadioGroup、Switch、Slider、Select。按钮计数、选择状态与拖动值均读取真实 Rust 模型。', '展示基本编辑与选择路径；中文 IME 尚未接通。剪贴板依赖安全上下文、手势及浏览器权限，不能视为已全面验收。'],
  data: ['树、列表与表格', 'Tree 展开/选择，List 选择/滚动，Table 行选择/列排序/分页。使用程序生成数据，事件记录包含实际选择键。', '这是组件数据展示，不会读写本机目录，也不代表文件管理、百万行性能或资产导入验收。'],
  layout: ['标签页与布局', 'Tabs 切换会更新下方内容；FlexBox 水平排列和换行，原 Container 管理纵向滚动。按钮操作回传真实计数。', '这是布局组件演示；工作台拖拽停靠、多窗口和完整编辑器未在本页覆盖。'],
  feedback: ['反馈与菜单', 'Menu 命令选择、Tooltip 悬停、Alert 关闭；真实 Modal 可打开、确认、取消、Escape 关闭和拖动标题栏。', '菜单只记录演示命令，不执行文件操作。Drawer、Popover、复杂嵌套弹层暂未纳入此组。'],
};
const requested = new URLSearchParams(location.search).get('gallery');
const category = requested || 'basic';
const input = document.querySelector('#font');
const status = document.querySelector('#status');
const events = document.querySelector('#events');
const viewport = document.querySelector('#viewport');
const originalLog = console.log.bind(console);
const records = [];
console.log = (...args) => {
  originalLog(...args);
  for (const value of args) {
    if (typeof value !== 'string') continue;
    if (value.startsWith('XOR_UI_')) {
      records.push(value);
      if (records.length > 8) records.shift();
      events.textContent = records.join('\n\n');
      if (value.startsWith('XOR_UI_PRESENTED:') || value.startsWith('XOR_UI_GALLERY_PRESENTED:')) {
        status.textContent = '首帧已由 Rust 后端实际呈现。请操作下方组件，查看状态变化。';
      }
    } else if (value.includes('失败：')) {
      status.textContent = value;
    }
  }
};
window.addEventListener('error', event => { status.textContent = `运行失败：${event.message}`; });
window.addEventListener('unhandledrejection', event => { status.textContent = `运行失败：${event.reason}`; });
// winit原宿主将Canvas挂到body；只搬运其节点，不创建另一绘图表面或改动DIP尺寸。
const observer = new MutationObserver(() => {
  const canvas = document.querySelector('canvas');
  if (canvas) { viewport.append(canvas); observer.disconnect(); }
});
observer.observe(document.body, { childList: true });

try {
  if (!pages[category]) throw new Error('未知分类，请从上方导航选择演示。');
  const [title, coverage, limitations] = pages[category];
  document.querySelector('#title').textContent = title;
  document.querySelector('#coverage').textContent = coverage;
  document.querySelector('#limitations').textContent = limitations;
  for (const link of document.querySelectorAll('nav a')) {
    const key = new URL(link.href).searchParams.get('gallery') || 'basic';
    if (key === category) link.setAttribute('aria-current', 'page');
  }
  if (!navigator.gpu) throw new Error('当前浏览器或设备没有提供 WebGPU，请使用 HTTPS 或 localhost。');
  await init();
  status.textContent = '模块已加载，可一键使用开源示例字体，或选择本机字体。';
  bindFontStart(input, document.querySelector('#bundled-font'), status, font => {
    if (category === 'basic') start(font); else start_gallery(font, category);
  });
} catch (error) { status.textContent = String(error); }
