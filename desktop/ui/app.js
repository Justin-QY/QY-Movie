/* =========================================================
   QY MOVIE · 网页版前端
   原生 JS 单页应用：首页 / 搜索 / 详情 / 直播 / 源管理 / 设置
   ========================================================= */
'use strict';

/* ---------------- 常量与工具 ---------------- */

const TOKEN_KEY = 'qy_token';
const SITE_KEY = 'qy_site';
const THEME_KEY = 'qy_theme';

const $ = (selector, root = document) => root.querySelector(selector);
const $$ = (selector, root = document) => Array.from(root.querySelectorAll(selector));

const PLACEHOLDER = 'data:image/svg+xml;charset=UTF-8,' + encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" width="300" height="450" viewBox="0 0 300 450">' +
  '<rect width="300" height="450" fill="#ececef"/>' +
  '<g fill="none" stroke="#b0b0b5" stroke-width="6" stroke-linecap="round" stroke-linejoin="round">' +
  '<rect x="98" y="176" width="104" height="82" rx="13"/>' +
  '<path d="M98 242l29-29 24 24 18-14 33 33"/><circle cx="176" cy="201" r="8"/>' +
  '</g><text x="150" y="300" text-anchor="middle" font-family="Arial,sans-serif" ' +
  'font-size="14" letter-spacing="2" fill="#98989d">QY MOVIE</text></svg>'
);

const ICONS = {
  home: '<path d="M3 10.5 12 3l9 7.5"/><path d="M5 9.5V21h14V9.5"/><path d="M9.5 21v-6h5v6"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.8-3.8"/>',
  live: '<rect x="3" y="6" width="18" height="13" rx="3"/><path d="m10 10 5 3-5 3z"/><path d="M8 3 5 6m11-3 3 3"/>',
  server: '<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v6c0 1.7 3.6 3 8 3s8-1.3 8-3V5"/><path d="M4 11v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6"/>',
  settings: '<circle cx="12" cy="12" r="3.2"/><path d="M19.4 15a1.7 1.7 0 0 0 .34 1.87l.06.06-2.83 2.83-.06-.06A1.7 1.7 0 0 0 15 19.4a1.7 1.7 0 0 0-1.02 1.56V21h-4v-.08A1.7 1.7 0 0 0 9 19.4a1.7 1.7 0 0 0-1.87.34l-.06.06-2.83-2.83.06-.06A1.7 1.7 0 0 0 4.6 15a1.7 1.7 0 0 0-1.56-1.02H3v-4h.08A1.7 1.7 0 0 0 4.6 9a1.7 1.7 0 0 0-.34-1.87l-.06-.06 2.83-2.83.06.06A1.7 1.7 0 0 0 9 4.6a1.7 1.7 0 0 0 1.02-1.56V3h4v.08A1.7 1.7 0 0 0 15 4.6a1.7 1.7 0 0 0 1.87-.34l.06-.06 2.83 2.83-.06.06A1.7 1.7 0 0 0 19.4 9a1.7 1.7 0 0 0 1.56 1.02H21v4h-.08A1.7 1.7 0 0 0 19.4 15Z"/>',
  refresh: '<path d="M20 11a8 8 0 1 0-2.3 6.7"/><path d="M20 4v7h-7"/>',
  play: '<path d="M8 5.5v13l10-6.5z"/>',
  x: '<path d="m6 6 12 12M18 6 6 18"/>',
  fullscreen: '<path d="M8 3H3v5m13-5h5v5M8 21H3v-5m13 5h5v-5"/>',
  alert: '<path d="M12 3 2.8 20h18.4L12 3Z"/><path d="M12 9v5"/><path d="M12 17.5v.1"/>',
  check: '<path d="m4 12.5 5 5L20 6.5"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v6"/><path d="M12 7.5v.1"/>',
  lock: '<rect x="4" y="10" width="16" height="11" rx="3"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/><path d="M12 14.5v2.5"/>',
  eye: '<path d="M2.5 12S6 5.8 12 5.8 21.5 12 21.5 12 18 18.2 12 18.2 2.5 12 2.5 12Z"/><circle cx="12" cy="12" r="3"/>',
  arrowLeft: '<path d="m14.5 5-7 7 7 7"/><path d="M20 12H7.5"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  trash: '<path d="M4 7h16"/><path d="M9 7V4h6v3"/><path d="M6 7l1 13h10l1-13"/><path d="M10 11v5m4-5v5"/>',
  tv: '<rect x="3" y="6" width="18" height="13" rx="3"/><path d="m10 10 5 3-5 3z"/><path d="M8 3 5 6m11-3 3 3"/>',
  film: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M7 4v16m10-16v16M3 9h4m10 0h4M3 15h4m10 0h4"/>',
  external: '<path d="M14 4h6v6"/><path d="M20 4 10 14"/><path d="M19 13v6H5V5h6"/>',
  filter: '<path d="M4 6h16M7 12h10M10 18h4"/>',
  chevronRight: '<path d="m9 5 7 7-7 7"/>',
  moon: '<path d="M20.2 14.2A8.4 8.4 0 0 1 9.8 3.8 8.5 8.5 0 1 0 20.2 14.2Z"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4M2 12h2m16 0h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  heart: '<path d="M12 20.3s-7.6-4.7-7.6-10.1A4.3 4.3 0 0 1 12 7.4a4.3 4.3 0 0 1 7.6 2.8c0 5.4-7.6 10.1-7.6 10.1Z"/>',
  heartFilled: '<path d="M12 20.3s-7.6-4.7-7.6-10.1A4.3 4.3 0 0 1 12 7.4a4.3 4.3 0 0 1 7.6 2.8c0 5.4-7.6 10.1-7.6 10.1Z" fill="currentColor"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7.2V12l3.2 2"/>'
};

function icon(name) {
  return '<svg viewBox="0 0 24 24" aria-hidden="true">' + (ICONS[name] || ICONS.film) + '</svg>';
}

function esc(value) {
  return String(value == null ? '' : value).replace(/[&<>"']/g, (ch) => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;'
  }[ch]));
}

function clampInt(value, fallback = 0) {
  const n = Number(value);
  return Number.isFinite(n) ? n : fallback;
}

function hostOf(url) {
  try {
    return new URL(url).host;
  } catch (err) {
    return '自定义片源';
  }
}

function metaJoin(parts) {
  return parts
    .filter((item) => item !== undefined && item !== null && String(item).trim() !== '')
    .map((item) => esc(item))
    .join('<span class="dot"></span>');
}

function toInt(value, fallback = 0) {
  const n = Number.parseInt(value, 10);
  return Number.isFinite(n) ? n : fallback;
}

/** 秒 → "12:34" / "1:02:03" */
function formatClock(seconds) {
  const total = Math.max(0, Math.floor(Number(seconds) || 0));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const pad = (n) => String(n).padStart(2, '0');
  return h > 0 ? h + ':' + pad(m) + ':' + pad(s) : m + ':' + pad(s);
}

/** 毫秒时间戳 → "3 分钟前" */
function formatAgo(ts) {
  const t = Number(ts) || 0;
  if (!t) return '';
  const diff = Math.max(0, Date.now() - t) / 1000;
  if (diff < 60) return '刚刚';
  if (diff < 3600) return Math.floor(diff / 60) + ' 分钟前';
  if (diff < 86400) return Math.floor(diff / 3600) + ' 小时前';
  if (diff < 86400 * 30) return Math.floor(diff / 86400) + ' 天前';
  const d = new Date(t);
  const pad = (n) => String(n).padStart(2, '0');
  return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate());
}

function appendToken(url) {
  if (!token) return url;
  return url + (url.includes('?') ? '&' : '?') + 'token=' + encodeURIComponent(token);
}

function isHlsUrl(url) {
  return /m3u8/i.test(String(url || ''));
}

function libHlsAvailable() {
  return typeof window.Hls !== 'undefined';
}

function nativeHlsAvailable() {
  try {
    return document.createElement('video').canPlayType('application/vnd.apple.mpegurl') !== '';
  } catch (err) {
    return false;
  }
}

/* ---------------- 状态 ---------------- */

let token = localStorage.getItem(TOKEN_KEY) || '';
// 支持通过 https://domain/?token=xxx 首次登录，并立即从地址栏移除，避免书签泄露。
try {
  const queryToken = new URLSearchParams(location.search).get('token');
  if (queryToken) {
    token = queryToken.trim();
    if (token) localStorage.setItem(TOKEN_KEY, token);
    const clean = location.pathname + location.hash;
    history.replaceState(null, '', clean || '/');
  }
} catch (err) { /* ignore */ }
let loadingDepth = 0;
let navSeq = 0;
let homeSeq = 0;
let listSeq = 0;
let detailSeq = 0;
let searchSeq = 0;
let liveSeq = 0;
let tokenPrompt = null;
let hlsPlayer = null;
let currentMedia = null;
let lastPlayRequest = null;
let appVersion = '';

// 正在播放的影片上下文，用于上报观看进度（直播不记录）
let playContext = null;
// 播放器加载完成后需要跳转到的位置（秒）
let pendingResume = 0;
let lastProgressAt = 0;
let lastProgressPosition = 0;

const state = {
  ready: false,
  app: null,
  route: { name: 'home', params: new URLSearchParams() },
  siteKey: '',

  home: null,
  categoryId: '',
  filters: {},
  list: { items: [], page: 0, hasMore: false, total: 0, pageCount: 0 },
  listLoading: false,
  listError: '',

  searchQ: '',
  search: null,
  searchTab: 'all',
  searchLoading: false,
  searchError: '',

  detail: null,
  detailSite: '',
  detailLine: 0,
  playingEp: '',
  detailLoading: false,
  detailError: '',

  liveSources: [],
  liveIndex: 0,
  liveData: null,
  liveGroup: '',
  liveQuery: '',
  liveLoading: false,
  liveError: '',

  pendingDelete: '',
  pendingDeleteTimer: null,

  // 收藏与观看历史（服务端持久化）
  library: { favorites: [], history: [] },
  libraryReady: false
};

/* ---------------- DOM ---------------- */

const els = {
  view: $('#view'),
  loadingBar: $('#loading-bar'),
  pageTitle: $('#page-title'),
  pageSub: $('#page-sub'),
  topSiteWrap: $('#top-site-wrap'),
  topSiteSelect: $('#top-site-select'),
  topSearchForm: $('#top-search-form'),
  topSearchInput: $('#top-search-input'),
  themeBtn: $('#theme-btn'),
  statSources: $('#stat-sources'),
  statSites: $('#stat-sites'),
  toastStack: $('#toast-stack'),

  playerLayer: $('#player-layer'),
  playerStage: $('#player-stage'),
  playerVideo: $('#player-video'),
  playerTitle: $('#player-title'),
  playerSub: $('#player-sub'),
  playerEngine: $('#player-engine'),
  playerLoading: $('#player-loading'),
  playerError: $('#player-error'),
  playerErrorText: $('#player-error-text'),
  playerRetry: $('#player-retry'),
  playerClose: $('#player-close'),
  playerClose2: $('#player-close-2'),
  playerFullscreen: $('#player-fullscreen'),

  tokenLayer: $('#token-layer'),
  tokenMessage: $('#token-message'),
  tokenForm: $('#token-form-modal'),
  tokenInput: $('#token-modal-input'),
  tokenCancel: $('#token-cancel')
};

/* ---------------- 主题 ---------------- */

function applyTheme(theme) {
  const next = theme === 'dark' ? 'dark' : 'light';
  document.documentElement.dataset.theme = next;
  localStorage.setItem(THEME_KEY, next);
  const meta = $('meta[name="theme-color"]');
  if (meta) meta.setAttribute('content', next === 'dark' ? '#000000' : '#f5f5f7');
  if (els.themeBtn) {
    els.themeBtn.setAttribute('aria-label', next === 'dark' ? '切换浅色主题' : '切换深色主题');
    els.themeBtn.setAttribute('title', next === 'dark' ? '切换浅色主题' : '切换深色主题');
  }
  $$('.theme-choice').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.theme === next);
  });
}

function toggleTheme() {
  applyTheme(document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark');
}

/* ---------------- 加载条 / Toast ---------------- */

function setLoading(on) {
  loadingDepth = Math.max(0, loadingDepth + (on ? 1 : -1));
  els.loadingBar.classList.toggle('is-active', loadingDepth > 0);
}

function toast(message, type = 'info') {
  if (!message) return;
  const node = document.createElement('div');
  node.className = 'toast toast-' + type;
  const iconName = type === 'error' ? 'alert' : type === 'success' ? 'check' : 'info';
  node.innerHTML =
    '<span class="toast-icon">' + icon(iconName) + '</span>' +
    '<span class="toast-text"></span>' +
    '<button class="toast-close" type="button" aria-label="关闭提示">' + icon('x') + '</button>';
  node.querySelector('.toast-text').textContent = message;
  els.toastStack.appendChild(node);

  const all = $$('.toast', els.toastStack);
  if (all.length > 4) all.slice(0, all.length - 4).forEach((item) => item.remove());

  requestAnimationFrame(() => node.classList.add('show'));
  const close = () => {
    node.classList.remove('show');
    setTimeout(() => node.remove(), 220);
  };
  node.querySelector('.toast-close').addEventListener('click', close);
  setTimeout(close, type === 'error' ? 5200 : 3200);
}

/* ---------------- 访问令牌 ---------------- */

function setToken(value) {
  token = String(value || '').trim();
  if (token) localStorage.setItem(TOKEN_KEY, token);
  else localStorage.removeItem(TOKEN_KEY);
}

function askToken(message) {
  if (tokenPrompt) return tokenPrompt.promise;

  let resolveFn;
  const promise = new Promise((resolve) => { resolveFn = resolve; });
  tokenPrompt = { promise, resolve: resolveFn };

  els.tokenMessage.textContent = message || '此服务已开启鉴权，请输入访问令牌后重试。';
  els.tokenInput.value = token || '';
  els.tokenLayer.hidden = false;
  requestAnimationFrame(() => els.tokenLayer.classList.add('is-open'));
  setTimeout(() => els.tokenInput.focus(), 60);
  return promise;
}

function settleToken(ok) {
  if (!tokenPrompt) return;
  const current = tokenPrompt;
  tokenPrompt = null;
  els.tokenLayer.classList.remove('is-open');
  setTimeout(() => {
    if (!tokenPrompt) els.tokenLayer.hidden = true;
  }, 180);
  current.resolve(ok);
}

/* ---------------- API ---------------- */

async function api(path, options = {}, retried = false) {
  setLoading(true);
  try {
    const headers = new Headers(options.headers || {});
    headers.set('Accept', 'application/json');
    if (token) headers.set('X-QY-Token', token);

    let res;
    try {
      res = await fetch(path, { ...options, headers, cache: 'no-store' });
    } catch (err) {
      throw new Error('无法连接服务端，请确认服务已启动');
    }

    const text = await res.text();
    let data = null;
    if (text) {
      try {
        data = JSON.parse(text);
      } catch (err) {
        data = text;
      }
    }

    if (res.status === 401) {
      if (!retried) {
        const ok = await askToken('此接口需要访问令牌，请输入后重试。');
        if (ok) return api(path, options, true);
      }
      throw new Error((data && data.error) || '访问令牌无效或已过期');
    }

    if (!res.ok) {
      throw new Error((data && data.error) || ('请求失败（HTTP ' + res.status + '）'));
    }

    return data;
  } finally {
    setLoading(false);
  }
}

function postJSON(path, payload) {
  return api(path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload || {})
  });
}

/* ---------------- 收藏 / 历史 ---------------- */

function applyLibrary(data) {
  state.library = {
    favorites: (data && Array.isArray(data.favorites)) ? data.favorites : [],
    history: (data && Array.isArray(data.history)) ? data.history : []
  };
  state.libraryReady = true;
}

async function loadLibrary() {
  try {
    applyLibrary(await api('/api/library'));
  } catch (err) {
    // 收藏/历史读取失败不影响浏览
    state.library = { favorites: [], history: [] };
    state.libraryReady = true;
  }
}

function favoriteEntry(site, id) {
  if (!site || !id) return null;
  return state.library.favorites.find((item) => item.source_key === site && item.id === id) || null;
}

function historyEntry(site, id) {
  if (!site || !id) return null;
  return state.library.history.find((item) => item.source_key === site && item.id === id) || null;
}

async function toggleFavorite(vod, site) {
  if (!vod || !vod.id || !site) return;
  const exists = favoriteEntry(site, vod.id);
  try {
    const data = exists
      ? await postJSON('/api/favorites/remove', { id: vod.id, source_key: site })
      : await postJSON('/api/favorites/add', {
        id: vod.id,
        source_key: site,
        source_name: vod.source_name || '',
        name: vod.name || '',
        pic: vod.pic || '',
        note: vod.note || ''
      });
    applyLibrary(data);
    toast(exists ? '已取消收藏' : '已加入收藏', 'success');
    renderDetailContent();
  } catch (err) {
    toast(err.message || '收藏操作失败', 'error');
  }
}

async function removeFavorite(site, id) {
  try {
    applyLibrary(await postJSON('/api/favorites/remove', { id, source_key: site }));
    toast('已取消收藏', 'success');
    renderFavoritesPage();
  } catch (err) {
    toast(err.message || '取消收藏失败', 'error');
  }
}

async function removeHistory(site, id) {
  try {
    applyLibrary(await postJSON('/api/history/remove', { id, source_key: site }));
    toast('已删除这条观看记录', 'success');
    renderHistoryPage();
  } catch (err) {
    toast(err.message || '删除失败', 'error');
  }
}

async function clearFavorites() {
  try {
    applyLibrary(await postJSON('/api/favorites/clear', {}));
    toast('收藏已清空', 'success');
    renderFavoritesPage();
  } catch (err) {
    toast(err.message || '清空失败', 'error');
  }
}

async function clearHistory() {
  try {
    applyLibrary(await postJSON('/api/history/clear', {}));
    toast('观看记录已清空', 'success');
    renderHistoryPage();
  } catch (err) {
    toast(err.message || '清空失败', 'error');
  }
}

/** 找到历史记录对应的线路 / 剧集下标，用于“继续观看”。 */
function resolveResumeTarget(vod, site) {
  const hist = historyEntry(site, vod && vod.id);
  if (!hist) return null;
  const flags = Array.isArray(vod.play_flags) ? vod.play_flags : [];
  let lineIndex = flags.findIndex((line) => (line.name || '') === (hist.flag || ''));
  if (lineIndex < 0) lineIndex = 0;
  const line = flags[lineIndex];
  const episodes = line && Array.isArray(line.episodes) ? line.episodes : [];
  let epIndex = Number(hist.episode_index) || 0;
  if (!episodes[epIndex]) {
    const byName = episodes.findIndex((ep) => (ep.name || '') === (hist.episode || ''));
    epIndex = byName >= 0 ? byName : 0;
  }
  return {
    lineIndex,
    epIndex,
    position: Number(hist.position) || 0,
    duration: Number(hist.duration) || 0,
    episode: hist.episode || '',
    flag: hist.flag || ''
  };
}

/** 上报观看进度。force=true 时忽略“至少看 5 秒”的限制（暂停 / 结束 / 关闭播放器）。 */
function reportProgress(force, finished) {
  if (!playContext) return;
  const video = els.playerVideo;
  const payload = {
    id: playContext.id,
    source_key: playContext.source_key,
    source_name: playContext.source_name,
    name: playContext.name,
    pic: playContext.pic,
    note: playContext.note,
    flag: playContext.flag,
    episode: playContext.episode,
    episode_index: playContext.episode_index,
    position: Number(video.currentTime) || 0,
    duration: Number.isFinite(video.duration) ? video.duration : 0
  };
  if (finished && payload.duration > 0) payload.position = payload.duration;
  if (!force && payload.position < 5) return;
  if (!force && Math.abs(payload.position - lastProgressPosition) < 1) return;

  lastProgressPosition = payload.position;
  postJSON('/api/history/add', payload).then(applyLibrary).catch(() => {});
}

/** 页面关闭时用 sendBeacon 兜底保存进度（令牌通过查询参数传递）。 */
function flushProgressBeacon() {
  if (!playContext) return;
  const video = els.playerVideo;
  const position = Number(video.currentTime) || 0;
  if (position < 5) return;
  const payload = {
    id: playContext.id,
    source_key: playContext.source_key,
    source_name: playContext.source_name,
    name: playContext.name,
    pic: playContext.pic,
    note: playContext.note,
    flag: playContext.flag,
    episode: playContext.episode,
    episode_index: playContext.episode_index,
    position,
    duration: Number.isFinite(video.duration) ? video.duration : 0
  };
  try {
    const blob = new Blob([JSON.stringify(payload)], { type: 'application/json' });
    navigator.sendBeacon(appendToken('/api/history/add'), blob);
  } catch (err) { /* 忽略 */ }
}

function onVideoTimeUpdate() {
  const now = Date.now();
  if (now - lastProgressAt < 5000) return;
  lastProgressAt = now;
  reportProgress(false, false);
}

/* ---------------- 路由 ---------------- */

const ROUTE_INFO = {
  home: { title: '首页', tag: '' },
  search: { title: '搜索', tag: '跨站点聚合' },
  detail: { title: '详情', tag: '影片详情' },
  favorites: { title: '收藏', tag: '我的片单' },
  history: { title: '历史', tag: '观看记录' },
  live: { title: '直播', tag: '电视直播' },
  sources: { title: '源管理', tag: '片源配置' },
  settings: { title: '设置', tag: '偏好与关于' }
};

function parseRoute() {
  let raw = (location.hash || '#/home').replace(/^#\/?/, '');
  if (!raw) raw = 'home';
  const qIndex = raw.indexOf('?');
  const path = qIndex >= 0 ? raw.slice(0, qIndex) : raw;
  const query = qIndex >= 0 ? raw.slice(qIndex + 1) : '';
  let name = path.split('/')[0] || 'home';
  if (!Object.prototype.hasOwnProperty.call(ROUTE_INFO, name)) name = 'home';
  return { name, params: new URLSearchParams(query) };
}

function navigate(hash) {
  if (location.hash === hash) {
    onHashChange();
  } else {
    location.hash = hash;
  }
}

function goHome() {
  navigate('#/home');
}

function goDetail(site, id) {
  navigate('#/detail?site=' + encodeURIComponent(site || '') + '&id=' + encodeURIComponent(id || ''));
}

function onHashChange() {
  state.route = parseRoute();
  closePlayer();
  updateChrome();
  window.scrollTo({ top: 0, behavior: 'auto' });
  renderRoute();
}

function supportedSites() {
  const sites = (state.app && Array.isArray(state.app.sites)) ? state.app.sites : [];
  return sites.filter((site) => site && site.supported !== false);
}

function hasSources() {
  return !!(state.app && Array.isArray(state.app.sources) && state.app.sources.length);
}

function currentSource() {
  if (!state.app) return null;
  const sources = state.app.sources || [];
  return sources.find((item) => item.active) ||
    sources.find((item) => item.url === state.app.active) ||
    sources[0] || null;
}

function currentSite() {
  return supportedSites().find((site) => site.key === state.siteKey) || null;
}

function ensureSite() {
  const sites = supportedSites();
  if (!sites.length) {
    state.siteKey = '';
    return;
  }
  if (!sites.some((site) => site.key === state.siteKey)) {
    const saved = localStorage.getItem(SITE_KEY);
    state.siteKey = (saved && sites.some((site) => site.key === saved))
      ? saved
      : sites[0].key;
  }
  localStorage.setItem(SITE_KEY, state.siteKey);
}

function updateChrome() {
  const sources = (state.app && state.app.sources) || [];
  const sites = supportedSites();
  els.statSources.textContent = String(sources.length);
  els.statSites.textContent = String(sites.length);

  if (sites.length && !sites.some((site) => site.key === state.siteKey)) ensureSite();

  const options = sites.length
    ? sites.map((site) => '<option value="' + esc(site.key) + '">' +
        esc(site.name || site.key) + '</option>').join('')
    : '<option value="">暂无站点</option>';
  els.topSiteSelect.innerHTML = options;
  els.topSiteSelect.value = state.siteKey || '';
  els.topSiteWrap.hidden = state.route.name !== 'home' || sites.length === 0;

  updateTopbar();
  updateNav();
}

function updateTopbar() {
  const info = ROUTE_INFO[state.route.name] || ROUTE_INFO.home;
  const source = currentSource();
  const sites = supportedSites();
  let title = info.title;
  let subParts = [];

  if (!state.ready) {
    els.pageTitle.textContent = title;
    els.pageSub.textContent = '正在连接服务…';
    return;
  }

  if (source) subParts.push(source.name || hostOf(source.url));
  subParts.push(sites.length + ' 个站点');
  if (info.tag) subParts.push(info.tag);

  if (state.route.name === 'detail' && state.detail && state.detail.name) {
    subParts.push(state.detail.name);
  }

  els.pageTitle.textContent = title;
  els.pageSub.textContent = subParts.join(' · ');

  if (state.route.name === 'search') {
    const q = state.route.params.get('q') || '';
    if (document.activeElement !== els.topSearchInput && els.topSearchInput.value !== q) {
      els.topSearchInput.value = q;
    }
  }
}

function updateNav() {
  let active = state.route.name;
  if (active === 'detail') active = 'home';
  $$('.nav-item, .tab-item[data-route]').forEach((item) => {
    item.classList.toggle('active', item.dataset.route === active);
  });
  const moreTab = $('#tab-more');
  if (moreTab) {
    moreTab.classList.toggle('active', ['history', 'sources', 'settings'].includes(active));
  }
  setMobileMore(false);
}

/* ---------------- 移动端“更多”面板 ---------------- */

function setMobileMore(open) {
  const layer = $('#mobile-more-layer');
  const trigger = $('#tab-more');
  if (!layer) return;
  if (open) {
    layer.hidden = false;
    requestAnimationFrame(() => layer.classList.add('is-open'));
  } else {
    layer.classList.remove('is-open');
    setTimeout(() => {
      if (!layer.classList.contains('is-open')) layer.hidden = true;
    }, 220);
  }
  if (trigger) trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
}

/* ---------------- 启动 ---------------- */

async function init() {
  applyTheme(localStorage.getItem(THEME_KEY) || 'light');
  bindEvents();
  state.route = parseRoute();
  updateChrome();
  els.view.innerHTML = bootSkeletonHtml();
  await retryBoot();
}

async function retryBoot() {
  els.view.innerHTML = bootSkeletonHtml();
  try {
    await refreshAppState();
    updateChrome();
    await renderRoute();
  } catch (err) {
    renderBootError(err);
  }
}

async function refreshAppState() {
  const data = await api('/api/state');
  state.app = data;
  if (data && data.version) appVersion = String(data.version);
  state.ready = true;
  ensureSite();
  applyEditionBranding();
  await loadLibrary();
}

function renderBootError(err) {
  state.ready = false;
  updateChrome();
  els.view.innerHTML = `
    <div class="state-card">
      <div class="state-icon is-error">${icon('alert')}</div>
      <h3>无法连接服务端</h3>
      <p>${esc(err && err.message ? err.message : '请确认 QY MOVIE 服务已启动，并且当前地址可访问。')}</p>
      <div class="state-actions">
        <button class="btn btn-primary" type="button" data-action="retry-boot">${icon('refresh')}重新连接</button>
        <button class="btn btn-ghost" type="button" data-action="go-sources">源管理</button>
      </div>
    </div>`;
}

function bootSkeletonHtml() {
  return `
    <div class="boot-wrap">
      <div class="boot-logo">QY</div>
      <div>正在连接 QY MOVIE 服务…</div>
      <span class="spinner" aria-hidden="true"></span>
    </div>`;
}

/* ---------------- 路由分发 ---------------- */

async function renderRoute() {
  const seq = ++navSeq;
  updateChrome();

  if (!state.ready) return;

  switch (state.route.name) {
    case 'home':
      return renderHomeRoute(seq);
    case 'search':
      return renderSearchRoute(seq);
    case 'detail':
      return renderDetailRoute(seq);
    case 'favorites':
      renderFavoritesPage();
      return;
    case 'history':
      renderHistoryPage();
      return;
    case 'live':
      return renderLiveRoute(seq);
    case 'sources':
      renderSourcesPage();
      return;
    case 'settings':
      renderSettingsPage();
      return;
    default:
      return renderHomeRoute(seq);
  }
}

/* ---------------- 首页 ---------------- */

function homeSkeletonHtml() {
  return `
    <div class="skeleton-hero">
      <div class="skeleton skeleton-hero-poster"></div>
      <div class="skeleton-hero-body">
        <div class="skeleton skeleton-line w30"></div>
        <div class="skeleton skeleton-line big"></div>
        <div class="skeleton skeleton-line w60"></div>
        <div class="skeleton skeleton-line w80"></div>
        <div class="skeleton skeleton-line w80"></div>
        <div class="skeleton skeleton-line w30"></div>
      </div>
    </div>
    <div class="section">
      <div class="section-head"><span class="section-bar"></span><span class="skeleton skeleton-line w30" style="width:100px;margin:0"></span></div>
      ${skeletonGridHtml(12)}
    </div>`;
}

async function renderHomeRoute(seq) {
  if (!hasSources()) {
    els.view.innerHTML = noSourcesHtml();
    return;
  }
  if (!supportedSites().length) {
    els.view.innerHTML = noSitesHtml();
    return;
  }
  ensureSite();
  els.view.innerHTML = homeSkeletonHtml();
  await loadHomeData();
}

async function loadHomeData() {
  const site = currentSite();
  if (!site) {
    els.view.innerHTML = noSitesHtml();
    return;
  }

  const nav = navSeq;
  const seq = ++homeSeq;
  els.view.innerHTML = homeSkeletonHtml();

  try {
    const data = await api('/api/home?site=' + encodeURIComponent(site.key));
    if (nav !== navSeq || seq !== homeSeq) return;
    state.home = data || {};
    state.categoryId = '';
    state.filters = {};
    state.list = { items: [], page: 0, hasMore: false, total: 0, pageCount: 0 };
    state.listLoading = false;
    state.listError = '';
    renderHomeContent();
    updateTopbar();
  } catch (err) {
    if (nav !== navSeq || seq !== homeSeq) return;
    els.view.innerHTML = errorState('首页加载失败', err.message, 'retry-home');
    toast(err.message, 'error');
  }
}

function activeCategory() {
  const categories = (state.home && state.home.categories) || [];
  if (!state.categoryId) return null;
  return categories.find((cat) => String(cat.id) === String(state.categoryId)) || null;
}

function renderHomeContent() {
  if (state.route.name !== 'home') return;
  const home = state.home || {};
  const categories = Array.isArray(home.categories) ? home.categories : [];
  const active = activeCategory();
  const recs = Array.isArray(home.recs) ? home.recs : [];
  if (state.categoryId && !active) state.categoryId = '';

  const catChips = [
    chipHtml('', '推荐', !state.categoryId),
    ...categories.map((cat) => chipHtml(
      String(cat.id),
      cat.name || '分类',
      String(state.categoryId) === String(cat.id)
    ))
  ].join('');

  const body = active
    ? listSectionHtml(active)
    : recsHtml(recs, continueWatchingHtml());
  // 推荐页也展示第一个分类的筛选项，选择筛选项后自动进入该分类
  const filterCategory = active || categories[0] || null;

  els.view.innerHTML = `
    <div class="page-toolbar">
      <div class="chips" id="cat-chips">${catChips}</div>
      <div class="toolbar-actions">
        <button class="icon-text-btn" type="button" data-action="refresh-home">${icon('refresh')}刷新首页</button>
      </div>
    </div>
    ${filterCategory ? filterBarHtml(filterCategory) : ''}
    <div class="fade-in">${body}</div>`;
}

function chipHtml(id, label, active) {
  return '<button class="chip' + (active ? ' active' : '') + '" type="button" ' +
    'data-action="category" data-id="' + esc(id) + '">' + esc(label) + '</button>';
}

function filterBarHtml(cat) {
  const filters = Array.isArray(cat.filters) ? cat.filters : [];
  if (!filters.length) return '';
  const selects = filters.map((filter) => {
    const key = filter.key || '';
    const currentValue = state.filters[key] == null ? '' : String(state.filters[key]);
    const values = Array.isArray(filter.values) ? filter.values : [];
    return `
      <label class="select-wrap">
        <span class="sr-only">${esc(filter.name || key)}</span>
        <select data-filter-key="${esc(key)}">
          <option value="">${esc(filter.name || key)}（全部）</option>
          ${values.map((value) => {
            const v = value && value.v != null ? String(value.v) : '';
            const n = value && value.n != null ? value.n : (value ? value.v : '');
            return '<option value="' + esc(v) + '"' + (currentValue === v ? ' selected' : '') + '>' +
              esc(n || v) + '</option>';
          }).join('')}
        </select>
      </label>`;
  }).join('');

  return `
    <div class="filter-bar">
      <span class="filter-label">${icon('filter')}筛选</span>
      ${selects}
      ${state.categoryId && state.list.total ? '<span class="filter-hint">共 ' + esc(state.list.total) + ' 部</span>' : ''}
    </div>`;
}

function recsHtml(recs, afterHero = '') {
  if (!recs.length) {
    return emptyState('这个站点还没有推荐内容', '可以试试切换分类、刷新片源，或换一个站点。', 'refresh-home', '刷新首页', 'film');
  }
  const hero = recs[0];
  const rest = recs.slice(1);
  const heroHtml = renderHero(hero);
  const gridHtml = rest.length ? `
    <section class="section">
      <div class="section-head">
        <span class="section-bar"></span>
        <h2>热门推荐</h2>
        <span class="section-count">${rest.length} 部</span>
      </div>
      <div class="poster-grid">${rest.map(posterCardHtml).join('')}</div>
    </section>` : '';
  return heroHtml + afterHero + gridHtml;
}

function renderHero(vod) {
  const site = vod.source_key || state.siteKey || '';
  const meta = metaJoin([vod.year, vod.area, vod.kind, vod.note]);
  return `
    <section class="hero-card">
      <div class="hero-poster" role="button" tabindex="0"
           data-action="detail" data-site="${esc(site)}" data-id="${esc(vod.id)}"
           aria-label="查看 ${esc(vod.name || '影片')} 详情">
        <img src="${esc(imgUrl(site, vod.pic))}" alt="${esc(vod.name || '')}" loading="lazy" decoding="async">
      </div>
      <div class="hero-body">
        <div class="hero-eyebrow"><span></span>今日推荐</div>
        <h2 class="hero-title">${esc(vod.name || '未命名影片')}</h2>
        <div class="meta-line">${meta || '<span class="muted">暂无更多信息</span>'}</div>
        <p class="hero-desc">${esc(vod.desc || '暂无简介。')}</p>
        <div class="hero-tags">
          ${vod.kind ? '<span class="badge badge-primary">' + esc(vod.kind) + '</span>' : ''}
          ${vod.year ? '<span class="badge">' + esc(vod.year) + '</span>' : ''}
          ${vod.area ? '<span class="badge">' + esc(vod.area) + '</span>' : ''}
        </div>
        <div class="hero-actions">
          <button class="btn btn-primary" type="button" data-action="play-hero">${icon('play')}立即播放</button>
          <button class="btn btn-ghost" type="button" data-action="detail"
                  data-site="${esc(site)}" data-id="${esc(vod.id)}">查看详情</button>
        </div>
      </div>
    </section>`;
}

function posterCardHtml(vod) {
  const site = vod.source_key || state.siteKey || '';
  const sub = [vod.kind, vod.year].filter(Boolean).join(' · ') || vod.note || '暂无备注';
  return `
    <article class="poster-card" tabindex="0" role="button"
             data-action="detail" data-site="${esc(site)}" data-id="${esc(vod.id)}"
             aria-label="查看 ${esc(vod.name || '影片')} 详情">
      <div class="poster-thumb">
        <img src="${esc(imgUrl(site, vod.pic))}" alt="${esc(vod.name || '')}" loading="lazy" decoding="async">
        ${(vod.merged_count || 1) > 1 ? '<span class="poster-merged">' + vod.merged_count + ' 源</span>' : ''}
        ${vod.note ? '<span class="poster-note">' + esc(vod.note) + '</span>' : ''}
      </div>
      <div class="poster-info">
        <h3>${esc(vod.name || '未命名影片')}</h3>
        <p>${esc(sub)}</p>
      </div>
    </article>`;
}

function listSectionHtml(cat) {
  const items = state.list.items || [];
  const head = `
    <div class="section-head">
      <span class="section-bar"></span>
      <h2>${esc(cat.name || '分类')}</h2>
      <span class="section-count">${state.list.total ? '共 ' + esc(state.list.total) + ' 部' : ''}</span>
    </div>`;

  if (state.listLoading && !items.length) {
    return head + skeletonGridHtml(12);
  }

  if (state.listError && !items.length) {
    return head + errorState('列表加载失败', state.listError, 'retry-list');
  }

  if (!items.length) {
    return head + emptyState('这个分类还没有内容', '换个分类或筛选条件试试。', 'refresh-home', '重新加载', 'film');
  }

  return head + `
    <div class="poster-grid">${items.map(posterCardHtml).join('')}</div>
    ${state.listError ? '<div class="alert-panel group-alert" style="margin-top:18px"><div class="alert-icon">' + icon('alert') + '</div><div class="alert-body"><strong>加载更多失败</strong><p>' + esc(state.listError) + '</p></div></div>' : ''}
    <div class="load-more-wrap">
      ${state.list.hasMore
        ? '<button class="btn btn-ghost" type="button" data-action="load-more"' + (state.listLoading ? ' disabled' : '') + '>' +
          (state.listLoading ? '<span class="spinner"></span>加载中…' : '加载更多') + '</button>'
        : '<span class="end-note">已经到底了</span>'}
    </div>`;
}

async function selectCategory(id) {
  const nextId = String(id || '');
  if (nextId && String(state.categoryId) === nextId) {
    await fetchList(1, true);
    return;
  }

  state.categoryId = nextId;
  state.filters = {};
  state.list = { items: [], page: 0, hasMore: false, total: 0, pageCount: 0 };
  state.listError = '';
  state.listLoading = false;

  if (!nextId) {
    renderHomeContent();
    return;
  }

  state.listLoading = true;
  renderHomeContent();
  await fetchList(1, true);
}

async function fetchList(page, replace) {
  const cat = activeCategory();
  const site = currentSite();
  if (!cat || !site) return;

  const nav = navSeq;
  const seq = ++listSeq;
  state.listLoading = true;
  state.listError = '';
  renderHomeContent();

  try {
    const filterText = encodeURIComponent(JSON.stringify(state.filters || {}));
    const data = await api(
      '/api/list?site=' + encodeURIComponent(site.key) +
      '&cat=' + encodeURIComponent(cat.id) +
      '&page=' + encodeURIComponent(page) +
      '&filters=' + filterText
    );
    if (nav !== navSeq || seq !== listSeq) return;

    const newItems = Array.isArray(data.items) ? data.items : [];
    if (replace) {
      state.list.items = newItems;
    } else {
      const existing = new Set(state.list.items.map((item) => String(item.id)));
      state.list.items = state.list.items.concat(newItems.filter((item) => !existing.has(String(item.id))));
    }
    state.list.page = toInt(data.page, page);
    state.list.hasMore = !!data.has_more;
    state.list.total = toInt(data.total, state.list.items.length);
    state.list.pageCount = toInt(data.page_count, 0);
    state.listLoading = false;
    renderHomeContent();
  } catch (err) {
    if (nav !== navSeq || seq !== listSeq) return;
    state.listLoading = false;
    state.listError = err.message;
    renderHomeContent();
    toast(err.message, 'error');
  }
}

/* ---------------- 搜索 ---------------- */

async function renderSearchRoute() {
  const q = (state.route.params.get('q') || '').trim();
  state.searchQ = q;
  updateTopbar();

  if (!q) {
    state.search = null;
    state.searchError = '';
    els.view.innerHTML = searchPromptHtml();
    return;
  }

  await performSearch(q);
}

async function performSearch(q) {
  q = String(q || '').trim();
  if (!q) {
    els.view.innerHTML = searchPromptHtml();
    return;
  }

  const nav = navSeq;
  const seq = ++searchSeq;
  state.searchQ = q;
  state.searchTab = 'merge';
  state.searchError = '';
  state.searchLoading = true;
  els.view.innerHTML = searchSkeletonHtml(q);

  try {
    const data = await api('/api/search?q=' + encodeURIComponent(q));
    if (nav !== navSeq || seq !== searchSeq) return;
    state.search = data || { groups: [], errors: [] };
    state.searchLoading = false;
    renderSearchResults();
    updateTopbar();
  } catch (err) {
    if (nav !== navSeq || seq !== searchSeq) return;
    state.searchLoading = false;
    state.searchError = err.message;
    els.view.innerHTML = errorState('搜索失败', err.message, 'retry-search');
    toast(err.message, 'error');
  }
}

function searchPromptHtml() {
  return `
    <div class="state-card">
      <div class="state-icon">${icon('search')}</div>
      <h3>聚合搜索</h3>
      <p>在上方输入片名、演员或关键词，QY MOVIE 会同时搜索当前片源中的所有站点，并按站点分组展示结果。</p>
      <div class="state-steps">
        <div class="state-step"><strong>输入关键词</strong>支持中文片名、演员名与拼音。</div>
        <div class="state-step"><strong>按站点分组</strong>结果页可切换站点标签查看。</div>
        <div class="state-step"><strong>点击播放</strong>进入详情后选择线路与剧集。</div>
      </div>
    </div>`;
}

function searchSkeletonHtml(q) {
  return `
    <div class="search-summary">正在聚合搜索 <strong>“${esc(q)}”</strong><span class="spinner" style="width:15px;height:15px;border-width:2px"></span></div>
    <div class="chips search-tabs">
      <span class="chip active chip-static">全部</span>
      <span class="chip chip-static">正在连接各站点…</span>
    </div>
    ${skeletonGridHtml(10)}`;
}

function renderSearchResults() {
  if (state.route.name !== 'search') return;
  const data = state.search || { groups: [], errors: [] };
  const groups = Array.isArray(data.groups) ? data.groups : [];
  const total = groups.reduce((sum, group) => sum + ((group.items && group.items.length) || 0), 0);
  const merged = mergeSearchGroups(groups);
  const tabs = [
    { key: 'merge', label: '聚合', count: merged.length },
    { key: 'all', label: '全部', count: total },
    ...groups.map((group, index) => ({
      key: String(index),
      label: group.source_name || group.source_key || ('源 ' + (index + 1)),
      count: (group.items && group.items.length) || 0
    }))
  ];

  if (!tabs.some((tab) => tab.key === state.searchTab)) state.searchTab = 'merge';
  const visibleGroups = state.searchTab === 'all'
    ? groups
    : [groups[toInt(state.searchTab, 0)]].filter(Boolean);

  const errors = Array.isArray(data.errors) ? data.errors.filter(Boolean).map(String) : [];
  const uniqueErrors = Array.from(new Set(errors));

  let html = `
    <div class="search-summary">
      关键词 <strong>“${esc(state.searchQ)}”</strong>
      <span class="muted">共 ${total} 条结果 · ${groups.length} 个站点返回</span>
    </div>
    <div class="chips search-tabs">
      ${tabs.map((tab) => `
        <button class="chip${state.searchTab === tab.key ? ' active' : ''}" type="button"
                data-action="search-tab" data-tab="${esc(tab.key)}">
          ${esc(tab.label)}<span class="chip-count">${tab.count}</span>
        </button>`).join('')}
    </div>`;

  html += searchErrorsHtml(uniqueErrors);

  if (!total && !uniqueErrors.length) {
    html += emptyState('没有找到相关结果', '换个关键词试试，或确认当前片源的站点是否支持搜索。', 'refresh-search', '重新搜索', 'search');
  }

  if (state.searchTab === 'merge') {
    if (merged.length) {
      html += `
        <section class="search-group">
          <div class="group-head">
            <span class="section-bar"></span>
            <h3>聚合结果</h3>
            <span class="section-count">${merged.length} 部 · 同名影片已合并</span>
          </div>
          <div class="poster-grid">${merged.map(posterCardHtml).join('')}</div>
        </section>`;
    }
  } else {
    visibleGroups.forEach((group) => {
      html += searchGroupHtml(group);
    });
  }

  els.view.innerHTML = html;
}

function searchTitleKey(name) {
  return String(name || '')
    .toLowerCase()
    .replace(/[\s\-_:：·.,，。!！?？'"“”‘’()（）\[\]【】]/g, '');
}

function mergeSearchGroups(groups) {
  const map = new Map();
  const out = [];
  groups.forEach((group) => {
    const sourceKey = group.source_key || '';
    const sourceName = group.source_name || sourceKey;
    (group.items || []).forEach((item) => {
      const key = searchTitleKey(item.name);
      const source = { key: item.source_key || sourceKey, name: sourceName };
      if (!key) {
        out.push({ ...item, source_key: source.key, merged_count: 1, merged_sources: [source] });
        return;
      }
      const hit = map.get(key);
      if (hit) {
        hit.merged_count += 1;
        hit.merged_sources.push(source);
      } else {
        const vod = {
          ...item,
          source_key: source.key,
          merged_count: 1,
          merged_sources: [source]
        };
        map.set(key, vod);
        out.push(vod);
      }
    });
  });
  return out;
}

function searchErrorsHtml(errors) {
  if (!errors.length) return '';
  return `
    <div class="alert-panel">
      <div class="alert-icon">${icon('alert')}</div>
      <div class="alert-body">
        <strong>部分站点搜索失败</strong>
        <ul>${errors.map((err) => '<li>' + esc(err) + '</li>').join('')}</ul>
      </div>
    </div>`;
}

function searchGroupHtml(group) {
  const items = Array.isArray(group.items) ? group.items : [];
  const sourceName = group.source_name || group.source_key || '未知站点';
  const error = group.error ? String(group.error) : '';
  return `
    <section class="search-group">
      <div class="group-head">
        <span class="section-bar"></span>
        <h3>${esc(sourceName)}</h3>
        <span class="section-count">${items.length} 条结果</span>
        ${group.source_key ? '<span class="group-source-key">' + esc(group.source_key) + '</span>' : ''}
      </div>
      ${error ? `<div class="alert-panel group-alert"><div class="alert-icon">${icon('alert')}</div><div class="alert-body"><strong>该站点搜索失败</strong><p>${esc(error)}</p></div></div>` : ''}
      ${items.length
        ? '<div class="poster-grid">' + items.map((item) => posterCardHtml({
            ...item,
            source_key: item.source_key || group.source_key
          })).join('') + '</div>'
        : (error ? '' : '<div class="group-empty">该站点没有返回结果</div>')}
    </section>`;
}

/* ---------------- 详情 ---------------- */

async function renderDetailRoute() {
  const site = state.route.params.get('site') || state.siteKey || '';
  const id = state.route.params.get('id') || '';
  state.detailSite = site;

  if (!id) {
    els.view.innerHTML = errorState('缺少影片信息', '请从首页或搜索结果进入详情页。', 'go-home', '返回首页');
    return;
  }

  state.detail = null;
  state.playingEp = '';
  state.detailLine = 0;
  els.view.innerHTML = detailSkeletonHtml();
  await loadDetail(site, id);
}

async function loadDetail(site, id) {
  const nav = navSeq;
  const seq = ++detailSeq;
  state.detailLoading = true;
  state.detailError = '';
  state.playingEp = '';

  try {
    const data = await api(
      '/api/detail?site=' + encodeURIComponent(site) +
      '&id=' + encodeURIComponent(id)
    );
    if (nav !== navSeq || seq !== detailSeq) return;
    const vod = data && data.vod ? data.vod : data;
    if (!vod || !vod.id) throw new Error('详情数据为空');
    state.detail = vod;
    state.detailSite = vod.source_key || site;
    state.detailLine = 0;
    state.detailLoading = false;
    renderDetailContent();
    updateTopbar();
  } catch (err) {
    if (nav !== navSeq || seq !== detailSeq) return;
    state.detailLoading = false;
    state.detailError = err.message;
    els.view.innerHTML = errorState('详情加载失败', err.message, 'retry-detail');
    toast(err.message, 'error');
  }
}

function detailSkeletonHtml() {
  return `
    <div class="detail-top">
      <span class="skeleton" style="width:96px;height:34px;border-radius:999px"></span>
    </div>
    <div class="detail-card">
      <div class="skeleton skeleton-poster"></div>
      <div class="skeleton-hero-body">
        <div class="skeleton skeleton-line w30"></div>
        <div class="skeleton skeleton-line big"></div>
        <div class="skeleton skeleton-line w60"></div>
        <div class="skeleton skeleton-line w80"></div>
        <div class="skeleton skeleton-line w80"></div>
        <div class="skeleton skeleton-line w30"></div>
      </div>
    </div>`;
}

function renderDetailContent() {
  if (state.route.name !== 'detail' || !state.detail) return;
  const vod = state.detail;
  const site = vod.source_key || state.detailSite || state.siteKey || '';
  const sourceName = vod.source_name ||
    (supportedSites().find((item) => item.key === site) || {}).name ||
    '未知来源';
  const lines = Array.isArray(vod.play_flags) ? vod.play_flags : [];

  if (state.detailLine >= lines.length) state.detailLine = 0;
  const activeLine = lines[state.detailLine] || null;
  const episodes = activeLine && Array.isArray(activeLine.episodes) ? activeLine.episodes : [];

  const fav = favoriteEntry(site, vod.id);
  const hist = historyEntry(site, vod.id);
  const resume = resolveResumeTarget(vod, site);
  const resumeLabel = resume && resume.position > 5
    ? '继续观看' + (resume.episode ? ' · ' + resume.episode : '') + ' ' + formatClock(resume.position)
    : '';

  const lineChips = lines.map((line, index) => `
    <button class="chip${index === state.detailLine ? ' active' : ''}" type="button"
            data-action="line" data-line="${index}">
      ${esc(line.name || ('线路 ' + (index + 1)))}
      <span class="chip-count">${(line.episodes && line.episodes.length) || 0}</span>
    </button>`).join('');

  const episodeButtons = episodes.map((episode, index) => {
    const key = state.detailLine + ':' + index;
    const watched = hist && (hist.flag || '') === (activeLine.name || '') &&
      Number(hist.episode_index) === index;
    return `<button class="episode-btn${state.playingEp === key ? ' is-playing' : ''}${watched ? ' is-watched' : ''}" type="button"
              data-action="episode" data-line="${state.detailLine}" data-ep="${index}"
              title="${esc(episode.name || ('第 ' + (index + 1) + ' 集'))}">
        ${esc(episode.name || ('第 ' + (index + 1) + ' 集'))}
      </button>`;
  }).join('');

  const meta = metaJoin([vod.year, vod.area, vod.kind, vod.note]);
  const totalEpisodes = lines.reduce((sum, line) => sum + ((line.episodes && line.episodes.length) || 0), 0);

  els.view.innerHTML = `
    <div class="detail-top">
      <button class="icon-text-btn" type="button" data-action="back">${icon('arrowLeft')}返回</button>
    </div>

    <section class="detail-card">
      <div class="detail-poster">
        <img src="${esc(imgUrl(site, vod.pic))}" alt="${esc(vod.name || '')}" loading="lazy" decoding="async">
      </div>
      <div class="detail-body">
        <div class="detail-title-row">
          <h1 class="detail-title">${esc(vod.name || '未命名影片')}</h1>
          ${vod.note ? '<span class="badge badge-primary">' + esc(vod.note) + '</span>' : ''}
        </div>
        <div class="detail-meta">${meta || '<span class="muted">暂无更多信息</span>'}</div>
        ${vod.director || vod.actor ? `
          <div class="detail-people">
            ${vod.director ? '<div><span>导演：</span>' + esc(vod.director) + '</div>' : ''}
            ${vod.actor ? '<div><span>主演：</span>' + esc(vod.actor) + '</div>' : ''}
          </div>` : ''}
        <p class="detail-desc">${esc(vod.desc || '暂无简介。')}</p>
        <div class="detail-stats">
          <span class="detail-stat"><strong>${lines.length}</strong>条线路</span>
          <span class="detail-stat"><strong>${totalEpisodes}</strong>集资源</span>
          <span class="detail-stat"><span>来源</span><strong>${esc(sourceName)}</strong></span>
        </div>
        <div class="detail-actions">
          ${resumeLabel ? `
            <button class="btn btn-primary" type="button" data-action="resume" ${episodes.length ? '' : 'disabled'}>
              ${icon('play')}${esc(resumeLabel)}
            </button>
            <button class="btn btn-ghost" type="button" data-action="play-detail" ${episodes.length ? '' : 'disabled'}>
              ${icon('play')}从头播放
            </button>
          ` : `
            <button class="btn btn-primary" type="button" data-action="play-detail" ${episodes.length ? '' : 'disabled'}>
              ${icon('play')}立即播放
            </button>
          `}
          <button class="btn btn-ghost${fav ? ' is-active' : ''}" type="button" data-action="toggle-fav">
            ${icon(fav ? 'heartFilled' : 'heart')}${fav ? '已收藏' : '收藏'}
          </button>
          <button class="btn btn-ghost" type="button" data-action="back">${icon('arrowLeft')}返回上一页</button>
        </div>
        ${hist ? `
          <p class="detail-resume">
            上次观看：${esc(hist.episode || '第 1 集')}
            ${hist.duration > 0 ? ' · ' + formatClock(hist.position) + ' / ' + formatClock(hist.duration) : ''}
            ${hist.updated ? ' · ' + formatAgo(hist.updated) : ''}
          </p>` : ''}
      </div>
    </section>

    <section class="play-section">
      <div class="play-lines">
        <span class="play-label">播放线路</span>
        ${lines.length ? '<div class="chips">' + lineChips + '</div>' : '<span class="muted">暂无可播放线路</span>'}
      </div>
      ${lines.length ? `
        <div class="episode-head">
          <strong>${esc(activeLine.name || ('线路 ' + (state.detailLine + 1)))}</strong>
          <span>共 ${episodes.length} 集 · 点击剧集开始播放</span>
        </div>
        ${episodes.length
          ? '<div class="episode-grid">' + episodeButtons + '</div>'
          : '<div class="state-card" style="margin:0"><div class="state-icon">' + icon('film') + '</div><h3>该线路暂无剧集</h3><p>请切换其他线路，或稍后刷新片源再试。</p></div>'}
      ` : `
        <div class="state-card" style="margin:0">
          <div class="state-icon">${icon('film')}</div>
          <h3>暂无可播放地址</h3>
          <p>该影片没有返回播放线路，可以返回尝试其他站点。</p>
        </div>
      `}
    </section>`;
}

/* ---------------- 收藏 / 历史页面 ---------------- */

function favoriteCardHtml(item) {
  const site = item.source_key || '';
  const sub = [item.source_name, item.note].filter(Boolean).join(' · ') || '已收藏';
  return `
    <article class="poster-card has-action" tabindex="0" role="button"
             data-action="detail" data-site="${esc(site)}" data-id="${esc(item.id)}"
             aria-label="查看 ${esc(item.name || '影片')} 详情">
      <div class="poster-thumb">
        <img src="${esc(imgUrl(site, item.pic))}" alt="${esc(item.name || '')}" loading="lazy" decoding="async">
        ${item.note ? '<span class="poster-note">' + esc(item.note) + '</span>' : ''}
        <button class="card-remove" type="button" data-action="remove-favorite"
                data-site="${esc(site)}" data-id="${esc(item.id)}"
                aria-label="取消收藏" title="取消收藏">${icon('x')}</button>
      </div>
      <div class="poster-info">
        <h3>${esc(item.name || '未命名影片')}</h3>
        <p>${esc(sub)}</p>
      </div>
    </article>`;
}

function historyCardHtml(item) {
  const site = item.source_key || '';
  const position = Number(item.position) || 0;
  const duration = Number(item.duration) || 0;
  const percent = duration > 0 ? Math.min(100, Math.round(position / duration * 100)) : 0;
  const progressText = duration > 0
    ? formatClock(position) + ' / ' + formatClock(duration)
    : formatClock(position);
  const sub = [progressText, formatAgo(item.updated)].filter(Boolean).join(' · ');
  return `
    <article class="poster-card has-action" tabindex="0" role="button"
             data-action="detail" data-site="${esc(site)}" data-id="${esc(item.id)}"
             aria-label="继续观看 ${esc(item.name || '影片')}">
      <div class="poster-thumb">
        <img src="${esc(imgUrl(site, item.pic))}" alt="${esc(item.name || '')}" loading="lazy" decoding="async">
        ${item.episode ? '<span class="poster-note">' + esc(item.episode) + '</span>' : ''}
        <button class="card-remove" type="button" data-action="remove-history"
                data-site="${esc(site)}" data-id="${esc(item.id)}"
                aria-label="删除记录" title="删除记录">${icon('x')}</button>
        <div class="poster-progress"><span style="width:${percent}%"></span></div>
      </div>
      <div class="poster-info">
        <h3>${esc(item.name || '未命名影片')}</h3>
        <p>${esc(sub)}</p>
      </div>
    </article>`;
}

function renderFavoritesPage() {
  const items = state.library.favorites;
  els.view.innerHTML = `
    <div class="page-intro">
      <p>收藏保存在服务端数据目录，换浏览器或换设备打开同一个服务都能看到。</p>
    </div>
    <div class="page-toolbar">
      <div class="chips"><span class="chip chip-static">${items.length} 部</span></div>
      <div class="toolbar-actions">
        ${items.length
          ? '<button class="icon-text-btn" type="button" data-action="clear-favorites">' + icon('trash') + '清空收藏</button>'
          : ''}
      </div>
    </div>
    ${items.length
      ? '<div class="poster-grid">' + items.map(favoriteCardHtml).join('') + '</div>'
      : emptyState('还没有收藏', '在影片详情页点击“收藏”，影片就会出现在这里。', 'go-home', '去首页看看', 'heart')}`;
}

function renderHistoryPage() {
  const items = state.library.history;
  els.view.innerHTML = `
    <div class="page-intro">
      <p>每部影片只保留最后观看的那一集和进度，打开详情页即可继续观看。</p>
    </div>
    <div class="page-toolbar">
      <div class="chips"><span class="chip chip-static">${items.length} 条</span></div>
      <div class="toolbar-actions">
        ${items.length
          ? '<button class="icon-text-btn" type="button" data-action="clear-history">' + icon('trash') + '清空历史</button>'
          : ''}
      </div>
    </div>
    ${items.length
      ? '<div class="poster-grid">' + items.map(historyCardHtml).join('') + '</div>'
      : emptyState('还没有观看记录', '播放任意影片超过 5 秒，就会自动记录在这里。', 'go-home', '去首页看看', 'clock')}`;
}

/** 首页顶部的“继续观看”区块。 */
function continueWatchingHtml() {
  const all = state.library.history;
  if (!all.length) return '';
  return `
    <section class="section" style="margin-top:0">
      <div class="section-head">
        <span class="section-bar"></span>
        <h2>继续观看</h2>
        <span class="section-count">${all.length} 条记录</span>
        <div class="section-actions">
          <button class="icon-text-btn" type="button" data-action="go-history">${icon('clock')}全部记录</button>
        </div>
      </div>
      <div class="poster-grid">${all.slice(0, 6).map(historyCardHtml).join('')}</div>
    </section>`;
}

/* ---------------- 播放 ---------------- */

function mediaTarget(rawUrl, headersB64) {
  const raw = String(rawUrl || '');
  if (!raw) return '';
  if (/^(data:|blob:)/i.test(raw)) return raw;
  if (/^\/(proxy|hls)\?/i.test(raw)) return appendToken(raw);

  const endpoint = isHlsUrl(raw) ? '/hls' : '/proxy';
  let url = endpoint + '?u=' + encodeURIComponent(raw);
  if (headersB64) url += '&h=' + encodeURIComponent(headersB64);
  if (token) url += '&token=' + encodeURIComponent(token);
  return url;
}

function openPlayer(title, sub) {
  setPlayerMeta(title, sub);
  els.playerError.hidden = true;
  els.playerLoading.hidden = false;
  if (els.playerLayer.hidden) {
    els.playerLayer.hidden = false;
    document.body.classList.add('player-open');
    requestAnimationFrame(() => els.playerLayer.classList.add('is-open'));
  }
}

function setPlayerMeta(title, sub) {
  els.playerTitle.textContent = title || '正在播放';
  els.playerSub.textContent = sub || '';
}

function setPlayerLoading(on) {
  els.playerLoading.hidden = !on;
}

function setPlayerError(message) {
  els.playerLoading.hidden = true;
  els.playerErrorText.textContent = message || '播放失败，请稍后重试。';
  els.playerError.hidden = false;
  els.playerEngine.textContent = '播放失败';
}

function destroyHls() {
  if (hlsPlayer) {
    try {
      hlsPlayer.destroy();
    } catch (err) {
      /* 忽略销毁异常 */
    }
    hlsPlayer = null;
  }
}

function resetVideo() {
  const video = els.playerVideo;
  try {
    video.pause();
  } catch (err) {
    /* 忽略 */
  }
  video.removeAttribute('src');
  try {
    video.load();
  } catch (err) {
    /* 忽略 */
  }
}

function closePlayer() {
  if (!els.playerLayer || els.playerLayer.hidden) return;
  reportProgress(true, false);
  destroyHls();
  resetVideo();
  currentMedia = null;
  playContext = null;
  pendingResume = 0;
  lastProgressPosition = 0;
  els.playerError.hidden = true;
  els.playerLoading.hidden = true;
  els.playerLayer.classList.remove('is-open');
  document.body.classList.remove('player-open');
  setTimeout(() => {
    if (!els.playerLayer.classList.contains('is-open')) els.playerLayer.hidden = true;
  }, 190);
}

function playMedia(rawUrl, headersB64, label, resumeAt) {
  if (!rawUrl) {
    setPlayerError('服务端没有返回可播放的地址。');
    return;
  }

  destroyHls();
  resetVideo();
  currentMedia = { url: rawUrl, headersB64: headersB64 || '', resumeAt: Number(resumeAt) || 0 };
  pendingResume = Number(resumeAt) || 0;
  lastProgressPosition = 0;
  els.playerError.hidden = true;
  setPlayerLoading(true);
  els.playerFootLabel = label || '';

  const target = mediaTarget(rawUrl, headersB64);
  const video = els.playerVideo;

  if (isHlsUrl(rawUrl)) {
    if (libHlsAvailable() && window.Hls.isSupported()) {
      els.playerEngine.textContent = 'hls.js';
      hlsPlayer = new window.Hls({
        enableWorker: true,
        lowLatencyMode: false,
        backBufferLength: 90,
        maxBufferLength: 40
      });

      hlsPlayer.on(window.Hls.Events.MANIFEST_PARSED, () => {
        setPlayerLoading(false);
        const playPromise = video.play();
        if (playPromise && playPromise.catch) playPromise.catch(() => {});
      });

      hlsPlayer.on(window.Hls.Events.ERROR, (event, data) => {
        if (!data || !data.fatal) return;
        let message = '视频流加载失败，可能是源站限制、访问令牌失效或网络异常。';
        if (data.type === window.Hls.ErrorTypes.MEDIA_ERROR) {
          message = '视频解码失败，当前浏览器可能不支持该视频编码。';
        } else if (data.type === window.Hls.ErrorTypes.NETWORK_ERROR) {
          message = 'HLS 视频流请求失败，请检查片源、网络或访问令牌。';
        }
        setPlayerError(message);
      });

      hlsPlayer.loadSource(target);
      hlsPlayer.attachMedia(video);
      return;
    }

    if (nativeHlsAvailable()) {
      els.playerEngine.textContent = '原生 HLS';
      video.src = target;
      video.load();
      const playPromise = video.play();
      if (playPromise && playPromise.catch) playPromise.catch(() => {});
      return;
    }

    els.playerEngine.textContent = 'HLS 不受支持';
    setPlayerError('当前浏览器不支持 HLS，且未能加载 hls.js。请更换浏览器或使用支持 HLS 的设备。');
    return;
  }

  els.playerEngine.textContent = '直链代理';
  video.src = target;
  video.load();
  const playPromise = video.play();
  if (playPromise && playPromise.catch) playPromise.catch(() => {});
}

async function startVodPlayback(vod, siteKey, lineIndex = 0, episodeIndex = 0, resumeAt = null) {
  if (!vod || !vod.id) {
    toast('缺少影片信息，无法播放', 'error');
    return;
  }

  const originSite = siteKey || vod.source_key || state.siteKey || '';
  lastPlayRequest = { vod, siteKey: originSite, lineIndex, episodeIndex, resumeAt };

  openPlayer(vod.name || '正在播放', '正在获取播放地址…');
  setPlayerLoading(true);
  els.playerError.hidden = true;

  let target = vod;
  try {
    // 首页推荐项可能只带摘要，需要先补取详情
    if (!Array.isArray(target.play_flags) || !target.play_flags.length) {
      const data = await api(
        '/api/detail?site=' + encodeURIComponent(originSite) +
        '&id=' + encodeURIComponent(vod.id)
      );
      target = data && data.vod ? data.vod : data;
      lastPlayRequest.vod = target;
    }

    const flags = Array.isArray(target.play_flags) ? target.play_flags : [];
    const line = flags[lineIndex] || flags[0];
    const episodes = line && Array.isArray(line.episodes) ? line.episodes : [];
    const episode = episodes[episodeIndex] || episodes[0];

    if (!line || !episode || !episode.url) {
      throw new Error('该影片暂无可播放的剧集地址');
    }

    setPlayerMeta(
      vod.name || target.name || '正在播放',
      [line.name, episode.name].filter(Boolean).join(' · ') || '在线播放'
    );
    setPlayerLoading(true);

    const site = target.source_key || originSite;
    const data = await api(
      '/api/resolve?site=' + encodeURIComponent(site) +
      '&flag=' + encodeURIComponent(line.name || '') +
      '&url=' + encodeURIComponent(episode.url)
    );

    if (data && data.is_page) {
      const pageUrl = data.page_url || data.url || '';
      if (!pageUrl) throw new Error('解析页地址为空');
      const win = window.open(pageUrl, '_blank');
      if (!win) {
        setPlayerError('浏览器拦截了新标签页，请允许弹窗后重试。');
        return;
      }
      try { win.opener = null; } catch (err) { /* 忽略 */ }
      toast('已在新标签页打开解析页面', 'info');
      closePlayer();
      return;
    }

    if (!data || !data.url) throw new Error('未获取到播放地址');

    const actualLine = flags.indexOf(line);
    const actualEpisode = episodes.indexOf(episode);
    state.playingEp = actualLine + ':' + actualEpisode;
    $$('.episode-btn').forEach((btn) => {
      const key = btn.dataset.line + ':' + btn.dataset.ep;
      btn.classList.toggle('is-playing', key === state.playingEp);
    });

    // 断点续播：显式传入 resumeAt 时直接使用；否则只有点的是上次那一集才自动续播
    let resumePosition = Number(resumeAt) || 0;
    if (resumeAt == null) {
      const hist = historyEntry(site, vod.id);
      if (hist && (hist.flag || '') === (line.name || '') && Number(hist.episode_index) === actualEpisode) {
        resumePosition = Number(hist.position) || 0;
      }
    }

    playContext = {
      id: vod.id,
      source_key: site,
      source_name: target.source_name || vod.source_name || '',
      name: target.name || vod.name || '',
      pic: target.pic || vod.pic || '',
      note: target.note || vod.note || '',
      flag: line.name || '',
      episode: episode.name || '',
      episode_index: actualEpisode >= 0 ? actualEpisode : 0
    };

    playMedia(data.url, data.headers_b64 || '', '', resumePosition);
  } catch (err) {
    currentMedia = null;
    playContext = null;
    setPlayerError(err && err.message ? err.message : '播放失败，请稍后重试。');
  }
}

function playHero() {
  const rec = state.home && state.home.recs ? state.home.recs[0] : null;
  if (!rec) {
    toast('当前没有可播放的推荐内容', 'error');
    return;
  }
  startVodPlayback(rec, rec.source_key || state.siteKey, 0, 0);
}

function retryPlayback() {
  if (currentMedia) {
    playMedia(currentMedia.url, currentMedia.headersB64, '', currentMedia.resumeAt);
    return;
  }
  if (lastPlayRequest) {
    startVodPlayback(
      lastPlayRequest.vod,
      lastPlayRequest.siteKey,
      lastPlayRequest.lineIndex,
      lastPlayRequest.episodeIndex,
      lastPlayRequest.resumeAt
    );
    return;
  }
  setPlayerError('没有可重试的播放记录。');
}

async function toggleFullscreen() {
  try {
    if (document.fullscreenElement) {
      await document.exitFullscreen();
      return;
    }
    if (els.playerStage.requestFullscreen) {
      await els.playerStage.requestFullscreen();
      return;
    }
    if (els.playerVideo.webkitEnterFullscreen) {
      els.playerVideo.webkitEnterFullscreen();
      return;
    }
    toast('当前浏览器不支持全屏', 'error');
  } catch (err) {
    toast('无法进入全屏：' + (err.message || '未知错误'), 'error');
  }
}

/* ---------------- 直播 ---------------- */

async function renderLiveRoute() {
  els.view.innerHTML = liveSkeletonHtml();
  await initLive();
}

function liveSkeletonHtml() {
  return `
    <div class="live-toolbar">
      <span class="skeleton" style="width:180px;height:38px;border-radius:999px"></span>
      <span class="skeleton" style="width:80px;height:34px;border-radius:999px"></span>
    </div>
    <div class="chips live-groups">
      <span class="skeleton" style="width:90px;height:36px;border-radius:999px"></span>
      <span class="skeleton" style="width:90px;height:36px;border-radius:999px"></span>
    </div>
    <div class="skeleton-channels">
      ${Array.from({ length: 12 }, () => '<div class="skeleton skeleton-channel"></div>').join('')}
    </div>`;
}

async function initLive() {
  const nav = navSeq;
  const seq = ++liveSeq;
  state.liveLoading = true;
  state.liveError = '';

  try {
    const sourceData = await api('/api/live');
    if (nav !== navSeq || seq !== liveSeq) return;

    state.liveSources = Array.isArray(sourceData.sources) ? sourceData.sources : [];
    if (!state.liveSources.length) {
      state.liveLoading = false;
      state.liveData = null;
      els.view.innerHTML = liveNoSourcesHtml();
      return;
    }

    if (!state.liveSources.some((item) => Number(item.index) === Number(state.liveIndex))) {
      state.liveIndex = Number(state.liveSources[0].index) || 0;
    }

    const data = await api('/api/live/load?index=' + encodeURIComponent(state.liveIndex));
    if (nav !== navSeq || seq !== liveSeq) return;

    state.liveData = data || { groups: [], epg: '' };
    state.liveGroup = '';
    state.liveQuery = '';
    state.liveLoading = false;
    renderLivePage();
    updateTopbar();
  } catch (err) {
    if (nav !== navSeq || seq !== liveSeq) return;
    state.liveLoading = false;
    state.liveError = err.message;
    els.view.innerHTML = errorState('直播加载失败', err.message, 'retry-live');
    toast(err.message, 'error');
  }
}

async function loadLiveData(index, keepFilters = false) {
  if (!state.liveSources.length) {
    await initLive();
    return;
  }

  const nav = navSeq;
  const seq = ++liveSeq;
  state.liveIndex = Number(index);
  state.liveLoading = true;
  state.liveError = '';
  if (!keepFilters) {
    state.liveGroup = '';
    state.liveQuery = '';
  }
  renderLivePage();

  try {
    const data = await api('/api/live/load?index=' + encodeURIComponent(state.liveIndex));
    if (nav !== navSeq || seq !== liveSeq) return;
    state.liveData = data || { groups: [], epg: '' };
    state.liveLoading = false;
    renderLivePage();
  } catch (err) {
    if (nav !== navSeq || seq !== liveSeq) return;
    state.liveLoading = false;
    state.liveError = err.message;
    renderLivePage();
    toast(err.message, 'error');
  }
}

function liveNoSourcesHtml() {
  return `
    <div class="state-card">
      <div class="state-icon">${icon('live')}</div>
      <h3>没有可用的直播源</h3>
      <p>当前片源配置中没有直播频道。可以在源管理中刷新配置，或换一个包含直播源的 TVBox 配置。</p>
      <div class="state-actions">
        <button class="btn btn-primary" type="button" data-action="retry-live">${icon('refresh')}重新加载</button>
        <button class="btn btn-ghost" type="button" data-action="go-sources">${icon('server')}源管理</button>
      </div>
    </div>`;
}

function normalizedLiveGroups() {
  const groups = (state.liveData && Array.isArray(state.liveData.groups)) ? state.liveData.groups : [];
  return groups.map((group, index) => ({
    name: group.name || ('分组 ' + (index + 1)),
    channels: Array.isArray(group.channels) ? group.channels : []
  }));
}

function renderLivePage() {
  if (state.route.name !== 'live') return;
  const sources = state.liveSources || [];
  const groups = normalizedLiveGroups();
  const allChannels = groups.reduce((sum, group) => sum + group.channels.length, 0);

  const sourceOptions = sources.map((source) => {
    const index = Number(source.index);
    return '<option value="' + esc(index) + '"' +
      (index === Number(state.liveIndex) ? ' selected' : '') + '>' +
      esc(source.name || ('直播源 ' + (index + 1))) + '</option>';
  }).join('');

  const groupChips = [
    '<button class="chip' + (!state.liveGroup ? ' active' : '') + '" type="button" data-action="live-group" data-group="">全部</button>',
    ...groups.map((group) => `
      <button class="chip${state.liveGroup === group.name ? ' active' : ''}" type="button"
              data-action="live-group" data-group="${esc(group.name)}">
        ${esc(group.name)}<span class="chip-count">${group.channels.length}</span>
      </button>`)
  ].join('');

  const content = state.liveLoading
    ? `<div class="skeleton-channels">${Array.from({ length: 12 }, () => '<div class="skeleton skeleton-channel"></div>').join('')}</div>`
    : state.liveError && !state.liveData
      ? errorState('直播加载失败', state.liveError, 'retry-live')
      : `<div id="live-channel-area">${liveChannelsHtml(groups)}</div>`;

  els.view.innerHTML = `
    <div class="live-toolbar">
      <label class="select-wrap">
        <span class="sr-only">直播源</span>
        <select id="live-source-select">${sourceOptions}</select>
      </label>
      <button class="btn btn-ghost btn-sm" type="button" data-action="live-refresh">${icon('refresh')}刷新</button>
      <span class="muted">${groups.length} 个分组 · ${allChannels} 个频道</span>
    </div>
    <div class="chips live-groups">${groupChips}</div>
    <div class="live-filter-row">
      <label class="filter-search">
        ${icon('search')}
        <input id="live-filter" type="search" placeholder="筛选频道…" value="${esc(state.liveQuery)}" autocomplete="off">
      </label>
      <span class="live-count" id="live-count">${filteredLiveChannels(groups).length} 个频道</span>
    </div>
    ${state.liveError && state.liveData ? '<div class="alert-panel group-alert"><div class="alert-icon">' + icon('alert') + '</div><div class="alert-body"><strong>刷新直播失败</strong><p>' + esc(state.liveError) + '</p></div></div>' : ''}
    ${content}`;
}

function filteredLiveChannels(groups) {
  const groupName = state.liveGroup;
  const keyword = state.liveQuery.trim().toLowerCase();
  const result = [];

  groups.forEach((group) => {
    if (groupName && group.name !== groupName) return;
    group.channels.forEach((channel) => {
      if (!channel) return;
      const name = String(channel.name || '');
      const groupLabel = String(channel.group || group.name || '');
      if (keyword) {
        const haystack = (name + ' ' + groupLabel).toLowerCase();
        if (!haystack.includes(keyword)) return;
      }
      result.push({ channel, group: group.name });
    });
  });

  return result;
}

function liveChannelsHtml(groups) {
  const channels = filteredLiveChannels(groups);
  if (!channels.length) {
    return emptyState('没有匹配的频道', '换一个分组或关键词试试。', '', '', 'tv');
  }

  return '<div class="channel-grid">' + channels.map(({ channel, group }) => {
    const name = channel.name || '未命名频道';
    const logo = channel.logo ? imgUrl(state.siteKey, channel.logo) : '';
    return `
      <article class="channel-card" tabindex="0" role="button"
               data-action="channel"
               data-url="${esc(channel.url || '')}"
               data-name="${esc(name)}"
               data-group="${esc(group || channel.group || '电视直播')}"
               aria-label="播放 ${esc(name)}">
        <span class="channel-logo">
          ${logo ? '<img src="' + esc(logo) + '" alt="" loading="lazy" decoding="async">' : icon('tv')}
        </span>
        <span class="channel-info">
          <strong>${esc(name)}</strong>
          <span>${esc(group || channel.group || '电视直播')}</span>
        </span>
        <span class="channel-play">${icon('play')}</span>
      </article>`;
  }).join('') + '</div>';
}

function updateLiveChannels() {
  const area = $('#live-channel-area');
  if (!area) return;
  const groups = normalizedLiveGroups();
  area.innerHTML = liveChannelsHtml(groups);
  const count = $('#live-count');
  if (count) count.textContent = filteredLiveChannels(groups).length + ' 个频道';
}

function playLiveChannel(channel) {
  const url = channel.url;
  const name = channel.name || '电视直播';
  if (!url) {
    toast('该频道没有可用的播放地址', 'error');
    return;
  }
  if (/^(rtmp|rtsp|mms):/i.test(url)) {
    toast('浏览器不支持 RTMP / RTSP 直播协议，请选择 HLS 或 HTTP 直链频道', 'error');
    return;
  }
  openPlayer(name, channel.group || '电视直播');
  setPlayerLoading(true);
  playContext = null;
  playMedia(url, '');
}

/* ---------------- 源管理 ---------------- */

function noSourcesHtml() {
  return `
    <div class="state-card">
      <div class="state-icon">${icon('server')}</div>
      <h3>还没有添加片源</h3>
      <p>QY MOVIE 网页版不内置任何影视内容。请先在「源管理」添加你自己的 TVBox / AVBox 配置地址，网站即可切换不同片源。</p>
      <div class="state-actions">
        <button class="btn btn-primary" type="button" data-action="go-sources">${icon('plus')}添加片源</button>
      </div>
      <div class="state-steps">
        <div class="state-step"><strong>1. 准备配置</strong>获取 TVBox / AVBox 的 JSON 配置地址。</div>
        <div class="state-step"><strong>2. 添加源</strong>填写名称与地址，设为当前源。</div>
        <div class="state-step"><strong>3. 开始浏览</strong>切换站点、分类、搜索与播放。</div>
      </div>
    </div>`;
}

function noSitesHtml() {
  return `
    <div class="state-card">
      <div class="state-icon is-error">${icon('alert')}</div>
      <h3>当前片源没有可用站点</h3>
      <p>配置可能为空、格式不兼容，或站点暂时不可用。可以刷新当前源，或切换到其他片源。</p>
      <div class="state-actions">
        <button class="btn btn-primary" type="button" data-action="reload-source">${icon('refresh')}刷新当前源</button>
        <button class="btn btn-ghost" type="button" data-action="go-sources">${icon('server')}源管理</button>
      </div>
    </div>`;
}

function renderSourcesPage() {
  if (!state.app) {
    els.view.innerHTML = errorState('片源状态不可用', '请先重新连接服务端。', 'retry-boot', '重新连接');
    return;
  }

  const sources = Array.isArray(state.app.sources) ? state.app.sources : [];
  const activeUrl = state.app.active || '';
  const activeSource = currentSource();

  els.view.innerHTML = `
    <div class="page-intro">
      <p>添加、切换或删除 TVBox / AVBox 配置。切换片源后会立即重新加载首页；所有片源都保存在服务端，网页只负责调用。</p>
    </div>

    <section class="form-card">
      <div class="card-head">
        <div class="card-title"><span class="section-bar"></span><h2>新增片源</h2></div>
        <span class="badge badge-primary">当前：${esc(activeSource ? (activeSource.name || hostOf(activeSource.url)) : '无')}</span>
      </div>
      <form class="source-form" id="source-add-form">
        <label class="field">
          <span>名称（可选）</span>
          <input name="name" type="text" placeholder="例如：家庭源" autocomplete="off" spellcheck="false">
        </label>
        <label class="field grow">
          <span>配置地址</span>
          <input name="url" type="text" inputmode="url" placeholder="https://example.com/config.json" autocomplete="off" spellcheck="false" required>
        </label>
        <label class="toggle">
          <input name="switch" type="checkbox" checked>
          <span class="toggle-track"></span>
          <span>添加后立即使用</span>
        </label>
        <button class="btn btn-primary" type="submit">${icon('plus')}添加片源</button>
      </form>
      <p class="hint">支持 TVBox / AVBox 的 JSON / XML 配置地址。若地址没有写 http(s)://，会自动按 http:// 处理。</p>
    </section>

    <section class="source-section">
      <div class="section-head">
        <span class="section-bar"></span>
        <h2>已保存片源</h2>
        <span class="section-count">${sources.length} 个</span>
        <div class="section-actions">
          <button class="btn btn-ghost btn-sm" type="button" data-action="reload-source">${icon('refresh')}刷新当前源</button>
        </div>
      </div>
      <div class="source-list">
        ${sources.length ? sources.map((source) => sourceRowHtml(source, activeUrl)).join('') : `
          <div class="state-card" style="margin:0;max-width:none;padding:34px 20px">
            <div class="state-icon">${icon('server')}</div>
            <h3>还没有保存的片源</h3>
            <p>使用上方表单添加第一个配置地址。</p>
          </div>`}
      </div>
    </section>

    <div class="info-banner">
      ${icon('info')}
      <span>切换片源只改变服务端的当前配置，不会删除其他源。刷新会重新从远端拉取配置；如果配置较大，可能需要几秒钟。删除当前源后，服务端会自动选择下一个可用源。</span>
    </div>`;
}

function sourceRowHtml(source, activeUrl) {
  const isActive = !!source.active || source.url === activeUrl;
  const pending = state.pendingDelete === source.url;
  const name = source.name || '未命名片源';
  return `
    <div class="source-row${isActive ? ' is-active' : ''}">
      <div class="source-icon">${icon('server')}</div>
      <div class="source-main">
        <div class="source-name">
          ${esc(name)}
          ${isActive ? '<span class="badge badge-primary">当前使用</span>' : '<span class="badge">已保存</span>'}
        </div>
        <div class="source-url" title="${esc(source.url)}">${esc(source.url)}</div>
      </div>
      <div class="source-actions">
        ${isActive
          ? '<button class="btn btn-ghost btn-sm" type="button" data-action="reload-source">' + icon('refresh') + '刷新</button>'
          : '<button class="btn btn-soft btn-sm" type="button" data-action="source-switch" data-url="' + esc(source.url) + '">' + icon('check') + '切换</button>'}
        <button class="btn btn-sm ${pending ? 'btn-danger' : 'btn-danger-soft'}" type="button"
                data-action="source-delete" data-url="${esc(source.url)}">
          ${pending ? '确认删除？' : '删除'}
        </button>
      </div>
    </div>`;
}

async function addSource(form) {
  const formData = new FormData(form);
  let name = String(formData.get('name') || '').trim();
  let url = String(formData.get('url') || '').trim();
  const shouldSwitch = formData.get('switch') != null;

  if (!url) {
    toast('请填写配置地址', 'error');
    return;
  }

  if (!/^https?:\/\//i.test(url)) url = 'http://' + url;
  try {
    const parsed = new URL(url);
    if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') throw new Error('bad protocol');
  } catch (err) {
    toast('配置地址格式不正确，请填写 http(s):// 地址', 'error');
    return;
  }

  if (!name) name = hostOf(url);

  const submit = form.querySelector('button[type="submit"]');
  if (submit) submit.disabled = true;

  try {
    const data = await postJSON('/api/sources', { name, url, switch: shouldSwitch });
    state.app = data;
    ensureSite();
    updateChrome();
    toast(shouldSwitch ? '片源已添加并切换' : '片源已添加', 'success');
    if (shouldSwitch) {
      navigate('#/home');
    } else {
      renderSourcesPage();
    }
  } catch (err) {
    toast(err.message, 'error');
    if (submit) submit.disabled = false;
  }
}

async function switchSource(url) {
  try {
    const data = await postJSON('/api/sources/switch', { url });
    state.app = data;
    ensureSite();
    updateChrome();
    toast('已切换片源，正在加载首页', 'success');
    navigate('#/home');
  } catch (err) {
    toast(err.message, 'error');
  }
}

async function reloadSourceConfig() {
  try {
    toast('正在重新加载片源配置…', 'info');
    const data = await api('/api/reload', { method: 'POST' });
    state.app = data;
    ensureSite();
    updateChrome();
    toast('片源配置已重新加载', 'success');
    if (state.route.name === 'home') {
      await loadHomeData();
    } else if (state.route.name === 'sources') {
      renderSourcesPage();
    }
  } catch (err) {
    toast(err.message, 'error');
  }
}

async function deleteSource(url) {
  if (!url) return;
  const wasActive = !!(state.app && (state.app.active === url ||
    (state.app.sources || []).some((item) => item.url === url && item.active)));

  try {
    const data = await postJSON('/api/sources/delete', { url });
    state.app = data;
    ensureSite();
    updateChrome();
    toast('片源已删除', 'success');

    if (wasActive || !(data.sources && data.sources.length)) {
      navigate('#/home');
    } else if (state.route.name === 'sources') {
      renderSourcesPage();
    }
  } catch (err) {
    toast(err.message, 'error');
    if (state.route.name === 'sources') renderSourcesPage();
  }
}

function requestDeleteSource(url) {
  if (state.pendingDelete !== url) {
    state.pendingDelete = url;
    clearTimeout(state.pendingDeleteTimer);
    state.pendingDeleteTimer = setTimeout(() => {
      state.pendingDelete = '';
      if (state.route.name === 'sources') renderSourcesPage();
    }, 4000);
    renderSourcesPage();
    return;
  }

  state.pendingDelete = '';
  clearTimeout(state.pendingDeleteTimer);
  deleteSource(url);
}

/* ---------------- 设置 ---------------- */

function renderSettingsPage() {
  const hasToken = !!token;
  const source = currentSource();
  const sites = supportedSites();
  const tokenRequired = !!(state.app && state.app.token_required);
  const hlsState = hlsStatusText();

  els.view.innerHTML = `
    <div class="page-intro">
      <p>访问令牌、界面主题与运行信息。令牌只保存在当前浏览器，不会写入服务端配置。</p>
    </div>

    <section class="settings-card">
      <div class="card-head">
        <div class="card-title"><span class="section-bar"></span><h2>访问令牌</h2></div>
        <span class="badge ${hasToken ? 'badge-success' : ''}">${hasToken ? '已设置' : '未设置'}</span>
      </div>
      <p>服务端开启鉴权后，所有 API 请求都会携带 <code>X-QY-Token</code>，图片、视频代理地址会自动追加 <code>token</code> 参数。若接口返回 401，页面也会弹出令牌输入框。</p>
      <form class="token-form" id="token-form">
        <label class="field">
          <span>令牌</span>
          <span class="input-with-action">
            <input id="settings-token" type="password" value="${esc(token)}" placeholder="输入访问令牌" autocomplete="off" spellcheck="false">
            <button class="input-eye" type="button" data-action="toggle-token" aria-label="显示或隐藏令牌">${icon('eye')}</button>
          </span>
        </label>
        <div class="token-actions">
          <button class="btn btn-primary" type="submit">保存令牌</button>
          <button class="btn btn-ghost" type="button" data-action="clear-token" ${hasToken ? '' : 'disabled'}>清空本地令牌</button>
        </div>
      </form>
      <p class="hint">${tokenRequired ? '服务端当前要求令牌；保存后会自动用于后续请求。' : '服务端当前未开启鉴权，令牌可以留空。'}</p>
    </section>

    <div class="settings-grid">
      <section class="settings-card">
        <div class="card-head">
          <div class="card-title"><span class="section-bar"></span><h2>外观主题</h2></div>
        </div>
        <p>浅色适合白天，深色适合夜间观看。顶栏的主题按钮也可以快速切换。</p>
        <div class="theme-choices">
          <button class="theme-choice${document.documentElement.dataset.theme !== 'dark' ? ' active' : ''}" type="button" data-action="set-theme" data-theme="light">
            ${icon('sun')}浅色界面
          </button>
          <button class="theme-choice${document.documentElement.dataset.theme === 'dark' ? ' active' : ''}" type="button" data-action="set-theme" data-theme="dark">
            ${icon('moon')}深色界面
          </button>
        </div>
      </section>

      <section class="settings-card">
        <div class="card-head">
          <div class="card-title"><span class="section-bar"></span><h2>运行状态</h2></div>
        </div>
        <div class="about-list">
          <div class="about-row"><span>当前片源</span><strong>${esc(source ? (source.name || hostOf(source.url)) : '未配置')}</strong></div>
          <div class="about-row"><span>站点数量</span><strong>${sites.length}</strong></div>
          <div class="about-row"><span>服务端鉴权</span><strong>${tokenRequired ? '已开启' : '未开启'}</strong></div>
          <div class="about-row"><span>HLS 播放能力</span><strong>${esc(hlsState)}</strong></div>
        </div>
      </section>
    </div>

    <section class="settings-card" style="margin-top:18px">
      <div class="card-head">
        <div class="card-title"><span class="section-bar"></span><h2>关于 QY MOVIE</h2></div>
        <span class="badge" id="about-badge">Web</span>
      </div>
      <div class="about-list">
        <div class="about-row"><span>应用</span><strong id="about-edition">QY MOVIE · 网页版</strong></div>
        <div class="about-row"><span>前端技术</span><strong>原生 HTML / CSS / JavaScript</strong></div>
        <div class="about-row"><span>播放内核</span><strong>HTML5 video + hls.js</strong></div>
        <div class="about-row"><span>片源来源</span><strong>用户自行导入的 TVBox / AVBox 配置</strong></div>
      </div>
      <div class="disclaimer">
        <strong>免责声明：</strong>QY MOVIE 不提供、不存储、不制作任何影视内容，也不对第三方片源站点的内容与可用性负责。
        本项目仅用于聚合用户自行导入的配置，供个人学习与局域网自托管使用。请确保你拥有观看相关内容的合法权利，
        并遵守当地法律法规以及片源站点的使用条款。请勿将本服务公开部署或用于商业用途。
      </div>
    </section>`;
  applyEditionBranding();
}

function hlsStatusText() {
  if (libHlsAvailable() && window.Hls.isSupported()) return 'hls.js 已就绪';
  if (nativeHlsAvailable()) return '浏览器原生 HLS';
  if (libHlsAvailable()) return '当前浏览器不支持 MSE';
  return 'hls.js 未加载';
}

function saveSettingsToken() {
  const input = $('#settings-token');
  if (!input) return;
  const value = input.value.trim();
  if (!value) {
    toast('请输入访问令牌', 'error');
    input.focus();
    return;
  }
  setToken(value);
  toast('访问令牌已保存', 'success');
  renderSettingsPage();
}

function clearLocalToken() {
  setToken('');
  toast('本地令牌已清除', 'success');
  renderSettingsPage();
}

/* ---------------- 通用视图片段 ---------------- */

function skeletonGridHtml(count) {
  return '<div class="poster-grid">' + Array.from({ length: count }, () => `
    <div class="skeleton-card">
      <div class="skeleton skeleton-poster"></div>
      <div class="skeleton skeleton-line w70"></div>
      <div class="skeleton skeleton-line w45"></div>
    </div>`).join('') + '</div>';
}

function errorState(title, message, action, label) {
  const actionButton = action
    ? '<button class="btn btn-primary" type="button" data-action="' + esc(action) + '">' +
      icon('refresh') + esc(label || '重新加载') + '</button>'
    : '';
  return `
    <div class="state-card">
      <div class="state-icon is-error">${icon('alert')}</div>
      <h3>${esc(title)}</h3>
      <p>${esc(message || '请稍后重试。')}</p>
      ${actionButton ? '<div class="state-actions">' + actionButton + '</div>' : ''}
    </div>`;
}

function emptyState(title, message, action, label, iconName) {
  return `
    <div class="state-card">
      <div class="state-icon">${icon(iconName || 'film')}</div>
      <h3>${esc(title)}</h3>
      <p>${esc(message || '')}</p>
      ${action ? '<div class="state-actions"><button class="btn btn-primary" type="button" data-action="' +
        esc(action) + '">' + icon('refresh') + esc(label || '重新加载') + '</button></div>' : ''}
    </div>`;
}

function imgUrl(site, pic) {
  if (!pic) return PLACEHOLDER;
  const picture = String(pic);
  if (/^(data:|blob:)/i.test(picture)) return picture;
  if (/^\/img\?/i.test(picture)) return appendToken(picture);

  let url = '/img?site=' + encodeURIComponent(site || '') +
    '&u=' + encodeURIComponent(picture);
  if (token) url += '&token=' + encodeURIComponent(token);
  return url;
}

/* ---------------- 事件 ---------------- */

function bindEvents() {
  els.topSearchForm.addEventListener('submit', (event) => {
    event.preventDefault();
    const q = els.topSearchInput.value.trim();
    if (!q) {
      toast('请输入搜索关键词', 'info');
      els.topSearchInput.focus();
      return;
    }
    navigate('#/search?q=' + encodeURIComponent(q));
  });

  els.topSiteSelect.addEventListener('change', (event) => {
    state.siteKey = event.target.value;
    localStorage.setItem(SITE_KEY, state.siteKey);
    updateChrome();
    if (state.route.name === 'home') {
      loadHomeData();
    } else {
      navigate('#/home');
    }
  });

  els.themeBtn.addEventListener('click', toggleTheme);

  const moreTab = $('#tab-more');
  const moreLayer = $('#mobile-more-layer');
  const moreClose = $('#mobile-more-close');
  if (moreTab) {
    moreTab.addEventListener('click', () => setMobileMore(true));
  }
  if (moreClose) {
    moreClose.addEventListener('click', () => setMobileMore(false));
  }
  if (moreLayer) {
    moreLayer.addEventListener('click', (event) => {
      if (event.target === moreLayer) setMobileMore(false);
    });
    $$('.sheet-row', moreLayer).forEach((row) => {
      row.addEventListener('click', () => setMobileMore(false));
    });
  }
  window.addEventListener('resize', () => {
    if (window.innerWidth > 920) setMobileMore(false);
  });

  els.view.addEventListener('click', onViewClick);
  els.view.addEventListener('change', onViewChange);
  els.view.addEventListener('submit', onViewSubmit);
  els.view.addEventListener('input', onViewInput);

  els.playerClose.addEventListener('click', closePlayer);
  els.playerClose2.addEventListener('click', closePlayer);
  els.playerRetry.addEventListener('click', retryPlayback);
  els.playerFullscreen.addEventListener('click', toggleFullscreen);
  els.playerLayer.addEventListener('click', (event) => {
    if (event.target === els.playerLayer) closePlayer();
  });

  els.playerVideo.addEventListener('playing', () => setPlayerLoading(false));
  els.playerVideo.addEventListener('canplay', () => {
    if (!els.playerError.hidden) return;
    setPlayerLoading(false);
  });
  els.playerVideo.addEventListener('loadedmetadata', () => {
    const video = els.playerVideo;
    const at = pendingResume;
    pendingResume = 0;
    if (at > 3 && Number.isFinite(video.duration) && at < video.duration - 3) {
      try { video.currentTime = at; } catch (err) { /* 忽略 */ }
      toast('已从上次观看的位置继续：' + formatClock(at), 'info');
    }
  });
  els.playerVideo.addEventListener('timeupdate', onVideoTimeUpdate);
  els.playerVideo.addEventListener('pause', () => reportProgress(true, false));
  els.playerVideo.addEventListener('ended', () => reportProgress(true, true));
  els.playerVideo.addEventListener('waiting', () => {
    if (els.playerLayer.hidden || !els.playerError.hidden) return;
    setPlayerLoading(true);
  });
  els.playerVideo.addEventListener('error', () => {
    if (els.playerLayer.hidden || !els.playerVideo.currentSrc) return;
    setPlayerError('视频加载失败，可能是源站限制、访问令牌失效或格式不受支持。');
  });

  els.tokenForm.addEventListener('submit', (event) => {
    event.preventDefault();
    const value = els.tokenInput.value.trim();
    if (!value) {
      toast('请输入访问令牌', 'error');
      els.tokenInput.focus();
      return;
    }
    setToken(value);
    settleToken(true);
  });

  els.tokenCancel.addEventListener('click', () => settleToken(false));

  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      const moreLayer = $('#mobile-more-layer');
      if (moreLayer && moreLayer.classList.contains('is-open')) {
        setMobileMore(false);
        return;
      }
      if (!els.tokenLayer.hidden) {
        settleToken(false);
        return;
      }
      if (!els.playerLayer.hidden && !document.fullscreenElement) {
        closePlayer();
        return;
      }
    }

    if ((event.key === 'Enter' || event.key === ' ') &&
        event.target && event.target.matches &&
        event.target.matches('[data-action]') &&
        !['BUTTON', 'A', 'INPUT', 'SELECT', 'TEXTAREA'].includes(event.target.tagName)) {
      event.preventDefault();
      event.target.click();
    }
  });

  // 图片加载失败时统一替换为占位图
  document.addEventListener('error', (event) => {
    const img = event.target;
    if (!(img instanceof HTMLImageElement)) return;
    if (img.dataset.noFallback) return;
    if (img.dataset.failed) return;
    img.dataset.failed = '1';
    img.src = PLACEHOLDER;
    img.classList.add('is-placeholder');
  }, true);

  window.addEventListener('hashchange', onHashChange);
  window.addEventListener('beforeunload', destroyHls);
  window.addEventListener('pagehide', flushProgressBeacon);
}

async function onViewClick(event) {
  const target = event.target.closest('[data-action]');
  if (!target || !els.view.contains(target)) return;
  const action = target.dataset.action;

  switch (action) {
    case 'retry-boot':
      retryBoot();
      break;

    case 'go-sources':
      navigate('#/sources');
      break;

    case 'go-home':
      goHome();
      break;

    case 'back':
      if (window.history.length > 1) window.history.back();
      else goHome();
      break;

    case 'refresh-home':
    case 'retry-home':
      loadHomeData();
      break;

    case 'refresh-search':
    case 'retry-search':
      performSearch(state.searchQ);
      break;

    case 'retry-detail':
      renderDetailRoute();
      break;

    case 'retry-live':
      if (state.liveSources.length) loadLiveData(state.liveIndex, true);
      else initLive();
      break;

    case 'live-refresh':
      if (state.liveSources.length) loadLiveData(state.liveIndex, true);
      else initLive();
      break;

    case 'category':
      selectCategory(target.dataset.id || '');
      break;

    case 'load-more':
      fetchList((state.list.page || 0) + 1, false);
      break;

    case 'retry-list':
      fetchList(state.list.page || 1, true);
      break;

    case 'detail': {
      const site = target.dataset.site || state.siteKey;
      const id = target.dataset.id || '';
      if (!id) {
        toast('缺少影片 ID', 'error');
        break;
      }
      goDetail(site, id);
      break;
    }

    case 'play-hero':
      playHero();
      break;

    case 'play-detail':
      if (state.detail) {
        startVodPlayback(state.detail, state.detailSite, state.detailLine, 0, 0);
      }
      break;

    case 'resume': {
      if (!state.detail) break;
      const target = resolveResumeTarget(state.detail, state.detailSite);
      if (!target) {
        startVodPlayback(state.detail, state.detailSite, state.detailLine, 0, 0);
        break;
      }
      startVodPlayback(state.detail, state.detailSite, target.lineIndex, target.epIndex, target.position);
      break;
    }

    case 'toggle-fav':
      if (state.detail) toggleFavorite(state.detail, state.detail.source_key || state.detailSite);
      break;

    case 'remove-favorite':
      removeFavorite(target.dataset.site || '', target.dataset.id || '');
      break;

    case 'remove-history':
      removeHistory(target.dataset.site || '', target.dataset.id || '');
      break;

    case 'clear-favorites':
      clearFavorites();
      break;

    case 'clear-history':
      clearHistory();
      break;

    case 'go-history':
      navigate('#/history');
      break;

    case 'go-favorites':
      navigate('#/favorites');
      break;

    case 'line': {
      const index = toInt(target.dataset.line, 0);
      state.detailLine = index;
      state.playingEp = '';
      renderDetailContent();
      break;
    }

    case 'episode': {
      const line = toInt(target.dataset.line, 0);
      const ep = toInt(target.dataset.ep, 0);
      if (state.detail) startVodPlayback(state.detail, state.detailSite, line, ep);
      break;
    }

    case 'search-tab':
      state.searchTab = target.dataset.tab || 'all';
      renderSearchResults();
      break;

    case 'live-group':
      state.liveGroup = target.dataset.group || '';
      renderLivePage();
      break;

    case 'channel':
      playLiveChannel({
        url: target.dataset.url || '',
        name: target.dataset.name || '电视直播',
        group: target.dataset.group || ''
      });
      break;

    case 'reload-source':
      reloadSourceConfig();
      break;

    case 'source-switch':
      switchSource(target.dataset.url || '');
      break;

    case 'source-delete':
      requestDeleteSource(target.dataset.url || '');
      break;

    case 'clear-token':
      clearLocalToken();
      break;

    case 'toggle-token': {
      const input = $('#settings-token');
      if (!input) break;
      input.type = input.type === 'password' ? 'text' : 'password';
      target.classList.toggle('is-on', input.type === 'text');
      break;
    }

    case 'set-theme':
      applyTheme(target.dataset.theme || 'light');
      break;

    default:
      break;
  }
}

function onViewChange(event) {
  const target = event.target;

  if (target.matches && target.matches('[data-filter-key]')) {
    const key = target.dataset.filterKey;
    if (target.value) state.filters[key] = target.value;
    else delete state.filters[key];

    // 在“推荐”页操作筛选时，自动进入第一个分类
    if (!activeCategory()) {
      const first = (state.home && state.home.categories && state.home.categories[0]) || null;
      if (!first) return;
      state.categoryId = String(first.id);
      state.list = { items: [], page: 0, hasMore: false, total: 0, pageCount: 0 };
      state.listError = '';
      state.listLoading = false;
    }

    fetchList(1, true);
    return;
  }

  if (target.id === 'live-source-select') {
    loadLiveData(Number(target.value), false);
  }
}

function onViewSubmit(event) {
  const form = event.target;
  if (form.id === 'source-add-form') {
    event.preventDefault();
    addSource(form);
    return;
  }
  if (form.id === 'token-form') {
    event.preventDefault();
    saveSettingsToken();
  }
}

function onViewInput(event) {
  const target = event.target;
  if (target.id === 'live-filter') {
    state.liveQuery = target.value;
    updateLiveChannels();
  }
}

/* ---------------- 版本标识 ---------------- */

function isDesktopShell() {
  return Boolean(window.__TAURI__) || /Tauri/i.test(navigator.userAgent || '');
}

function applyEditionBranding() {
  const desktop = isDesktopShell();
  const version = appVersion ? ` · v${appVersion}` : '';
  const name = desktop ? 'QY for Windows' : 'QY for WEB';
  document.documentElement.dataset.edition = desktop ? 'desktop' : 'web';
  document.title = name + version;
  const label = document.getElementById('edition-label');
  if (label) label.textContent = desktop ? 'for Windows' : 'for WEB';
  const titleEdition = document.getElementById('title-edition');
  if (titleEdition) titleEdition.textContent = desktop ? 'for Windows' : 'for WEB';
  const foot = document.getElementById('foot-edition');
  if (foot) foot.textContent = name + version;
  const badge = document.getElementById('about-badge');
  if (badge) badge.textContent = desktop ? 'Windows' : 'Web';
  const about = document.getElementById('about-edition');
  if (about) about.textContent = name + version;
}

/* ---------------- 启动 ---------------- */

applyEditionBranding();
init();

/* ---------------- Tauri 桌面外壳 ---------------- */

async function initTauriShell() {
  const api = window.__TAURI__;
  const getCurrentWindow = api && api.window && api.window.getCurrentWindow;
  if (!getCurrentWindow) return;

  const appWindow = getCurrentWindow();
  document.body.classList.add('is-tauri');

  const minBtn = document.getElementById('tauri-min');
  const maxBtn = document.getElementById('tauri-max');
  const closeBtn = document.getElementById('tauri-close');
  const closeLayer = document.getElementById('tauri-close-layer');
  const cancelBtn = document.getElementById('tauri-close-cancel');
  const exitBtn = document.getElementById('tauri-close-exit');
  let allowClose = false;

  const showClose = () => {
    if (!closeLayer) return;
    closeLayer.hidden = false;
    requestAnimationFrame(() => closeLayer.classList.add('is-open'));
  };
  const hideClose = () => {
    if (!closeLayer) return;
    closeLayer.classList.remove('is-open');
    setTimeout(() => { if (!closeLayer.classList.contains('is-open')) closeLayer.hidden = true; }, 180);
  };

  if (minBtn) {
    minBtn.addEventListener('click', () => { appWindow.minimize().catch(() => {}); });
  }
  if (maxBtn) {
    maxBtn.addEventListener('click', async () => {
      try {
        const maximized = await appWindow.isMaximized();
        if (maximized) await appWindow.unmaximize();
        else await appWindow.maximize();
      } catch (err) { /* ignore */ }
    });
  }
  if (closeBtn) {
    closeBtn.addEventListener('click', showClose);
  }
  if (cancelBtn) {
    cancelBtn.addEventListener('click', hideClose);
  }
  if (exitBtn) {
    exitBtn.addEventListener('click', async () => {
      allowClose = true;
      try { await appWindow.destroy(); } catch (err) { try { await appWindow.close(); } catch (e) {} }
    });
  }

  const titleLeft = document.querySelector('.tauri-title-left');
  if (titleLeft) {
    titleLeft.addEventListener('dblclick', async () => {
      try {
        const maximized = await appWindow.isMaximized();
        if (maximized) await appWindow.unmaximize();
        else await appWindow.maximize();
      } catch (err) { /* ignore */ }
    });
  }

  document.querySelectorAll('.tauri-resize').forEach((el) => {
    el.addEventListener('pointerdown', (event) => {
      event.preventDefault();
      const direction = el.dataset.resize || 'North';
      appWindow.startResizeDragging(direction).catch(() => {});
    });
  });

  try {
    await appWindow.onCloseRequested((event) => {
      if (allowClose) return;
      event.preventDefault();
      showClose();
    });
  } catch (err) {
    // 没有 window 权限时至少保留 min/max/close 按钮
  }
}

initTauriShell();
