// 只呈现Rust返回的目录；功能域/类型/能力声明不在网页维护第二份。
export function mountCatalog(catalog, params, category) {
  if (catalog.schema !== 'xor-ui-public-capabilities/1' || !Array.isArray(catalog.entries)) throw new Error('目录与WASM版本不一致，请重新部署同一构建。');
  const byId = id => document.getElementById(id);
  const selected = catalog.entries.find(item => item.id === params.get('component'))
    ?? catalog.entries.find(item => item.stories.includes(category));
  const domains = new Map(), rows = [];
  const href = (story, id) => {
    const query = new URLSearchParams(params);
    if (story) query.set('gallery', story);
    if (id) query.set('component', id); else query.delete('component');
    return `?${query}`;
  };
  for (const [key, story] of Object.entries(catalog.stories)) {
    const link = document.createElement('a'); link.href = href(key); link.textContent = story.title;
    if (key === category) link.setAttribute('aria-current', 'page');
    byId('story-links').append(link);
  }
  for (const item of catalog.entries) {
    if (!domains.has(item.domain)) {
      const section = document.createElement('details'); section.className = 'domain'; section.open = true;
      const heading = document.createElement('summary'); heading.textContent = item.domain_label;
      section.append(heading); byId('catalog').append(section); domains.set(item.domain, section);
    }
    const section = domains.get(item.domain);
    const story = item.stories.includes(category) ? category : item.stories.find(key => key !== 'basic') ?? item.stories[0];
    const link = document.createElement('a'); link.className = 'capability-link'; link.href = href(story, item.id);
    const name = document.createElement('span'); name.className = 'capability-name'; name.textContent = item.type;
    const stage = document.createElement('span'); stage.className = 'capability-stage'; stage.textContent = story ? '示例' : 'API';
    link.append(name, stage); link.title = `${item.api} · ${story ? '已装配交互示例' : '尚无对应示例，查看接口说明'}`;
    if (selected?.id === item.id) link.setAttribute('aria-current', 'page');
    rows.push({ link, item, section }); section.append(link);
  }
  const filter = () => {
    const query = byId('capability-search').value.trim().toLocaleLowerCase(); let count = 0;
    for (const { link, item } of rows) {
      link.hidden = !`${item.id} ${item.api} ${item.domain_label}`.toLocaleLowerCase().includes(query);
      if (!link.hidden) count++;
    }
    for (const section of domains.values()) {
      section.hidden = ![...section.querySelectorAll('.capability-link')].some(link => !link.hidden);
      if (query && !section.hidden) section.open = true;
    }
    byId('catalog-count').textContent = `${count} / ${catalog.registry_entries} 项登记 · 组件与基础设施`;
    byId('catalog-empty').hidden = count !== 0;
    const queryParams = new URLSearchParams(location.search);
    if (query) queryParams.set('q', byId('capability-search').value); else queryParams.delete('q');
    history.replaceState(null, '', `?${queryParams}`);
  };
  byId('capability-search').value = params.get('q') || '';
  byId('capability-search').addEventListener('input', filter); filter();
  if (selected) {
    byId('component-title').textContent = selected.type;
    byId('component-api').textContent = selected.api;
    byId('component-description').textContent = selected.stories.length ? '此类已接入左侧交互示例；每项交互与平台仍分别验收。' : '当前画面不演示此项。它保留在能力目录中，接口和后续示例可继续补齐。';
    byId('api-link').href = `../api/xor_ui/index.html?search=${encodeURIComponent(selected.type)}`;
    for (const [key, value] of [['功能域', selected.domain_label], ['职责', selected.role], ['接口状态', `${selected.api_stability}（不代表生产成熟）`], ['声明的交互', selected.declared_interactions.join(' / ') || '静态显示或基础服务']]) {
      const dt = document.createElement('dt'), dd = document.createElement('dd'); dt.textContent = key; dd.textContent = value; byId('component-facts').append(dt, dd);
    }
  }
  return selected;
}
