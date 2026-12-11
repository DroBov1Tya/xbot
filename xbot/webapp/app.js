'use strict';

// xbot Mini App. Static DOM lives in index.html; this file only fills text
// via textContent and builds lists with createElement (strict CSP, no HTML).

const I18N = {
  en: {
    loading: 'Loading…',
    outside_title: 'Open this app from the bot',
    outside_text: 'This page works only inside Telegram. Open it with the button in the bot chat.',
    fatal_title: 'Could not load',
    retry: 'Try again',
    tos_title: 'Terms of Service',
    tos_text: 'Before using the service, please read and accept the Terms of Service.',
    tos_read: 'Read the terms',
    tos_agree: 'I agree',
    tabs_label: 'Sections',
    tab_home: 'Home', tab_buy: 'Buy', tab_guide: 'Setup', tab_ref: 'Invite',
    sub_none: 'No subscription',
    sub_none_text: 'Buy a plan or start a free trial to get your connection link.',
    sub_active: 'Active until {date}',
    sub_expired: 'Subscription expired',
    sub_expired_text: 'Expired on {date}. Renew to reconnect.',
    days_left_one: '{n} day left', days_left_other: '{n} days left',
    days_one: '{n} day', days_other: '{n} days',
    conn_title: 'Connection link',
    conn_hint: 'Paste this link into the Happ app',
    copy: 'Copy', copied: 'Copied', copy_manual: 'Select the link and copy it manually',
    qr_show: 'Show QR code', qr_hide: 'Hide QR code', qr_alt: 'QR code of your connection link',
    trial_title: 'Free trial',
    trial_text: '{days} and {gb} GB of traffic for free.',
    trial_btn: 'Start free trial', trial_ok: 'Trial activated',
    buy_cta: 'Buy subscription', renew_cta: 'Renew subscription',
    method_label: 'Payment method', method_stars: 'Telegram Stars', method_crypto: 'Crypto',
    asset_label: 'Currency',
    plans_title: 'Plans', plans_empty: 'No plans are available right now.',
    traffic_gb: '{n} GB', traffic_unlimited: 'Unlimited traffic',
    pay: 'Pay', pay_plan: 'Pay for {plan}', quote_loading: 'Loading…', not_available: 'Not available',
    paid_note: 'Payment received. Activation takes up to a minute.',
    crypto_note: 'Pay in the bot that has just opened. The subscription activates automatically within about a minute after payment.',
    poll_timeout: 'Activation is taking longer than usual. Tap Refresh in a minute.',
    not_yet: 'Not activated yet. Try again in a moment.',
    activated: 'Subscription activated',
    refresh: 'Refresh', dismiss: 'Close',
    invoice_failed: 'Payment failed. Please try again.',
    guide_title: 'How to connect',
    guide_install: 'Install the Happ app from {store} using the button below.',
    guide_copy: 'Copy your connection link on the Home tab.',
    guide_paste: 'Open Happ, tap “+” and add the link from the clipboard.',
    guide_connect: 'Tap the connect button and allow the VPN connection.',
    download: 'Download from {store}',
    support_title: 'Need help?', support: 'Contact support',
    ref_title: 'Invite friends',
    ref_text: 'You get {bonus} for every friend who pays, plus {pct}% of their payments to your balance.',
    ref_link_label: 'Your invite link',
    share: 'Share',
    ref_invited: 'Friends invited', ref_earned: 'Days earned', ref_balance: 'Balance',
    err_unauthorized: 'Session expired. Reopen the app from the bot.',
    err_forbidden: 'Access denied.',
    err_rate_limited: 'Too many requests. Please wait a moment.',
    err_trial_used: 'You have already used the free trial.',
    err_plan_unavailable: 'This plan is not available.',
    err_tos_required: 'Please accept the Terms of Service first.',
    err_payment_unavailable: 'Payments are temporarily unavailable. Try again later.',
    err_internal: 'Something went wrong on our side. Try again later.',
    err_network: 'No connection. Check your internet and try again.',
    err_bad_link: 'Received an invalid link.',
    err_generic: 'Something went wrong. Please try again.',
  },
  ru: {
    loading: 'Загрузка…',
    outside_title: 'Откройте приложение из бота',
    outside_text: 'Эта страница работает только внутри Telegram. Откройте её кнопкой в чате с ботом.',
    fatal_title: 'Не удалось загрузить',
    retry: 'Повторить',
    tos_title: 'Условия использования',
    tos_text: 'Перед началом работы прочитайте и примите условия использования сервиса.',
    tos_read: 'Прочитать условия',
    tos_agree: 'Я согласен',
    tabs_label: 'Разделы',
    tab_home: 'Главная', tab_buy: 'Купить', tab_guide: 'Настройка', tab_ref: 'Друзья',
    sub_none: 'Нет подписки',
    sub_none_text: 'Купите тариф или включите пробный период, чтобы получить ссылку для подключения.',
    sub_active: 'Активна до {date}',
    sub_expired: 'Подписка истекла',
    sub_expired_text: 'Истекла {date}. Продлите, чтобы снова подключиться.',
    days_left_one: 'Остался {n} день', days_left_few: 'Осталось {n} дня',
    days_left_many: 'Осталось {n} дней', days_left_other: 'Осталось {n} дня',
    days_one: '{n} день', days_few: '{n} дня', days_many: '{n} дней', days_other: '{n} дня',
    conn_title: 'Ссылка для подключения',
    conn_hint: 'Вставьте эту ссылку в приложение Happ',
    copy: 'Копировать', copied: 'Скопировано', copy_manual: 'Выделите ссылку и скопируйте вручную',
    qr_show: 'Показать QR-код', qr_hide: 'Скрыть QR-код', qr_alt: 'QR-код ссылки для подключения',
    trial_title: 'Пробный период',
    trial_text: '{days} и {gb} ГБ трафика бесплатно.',
    trial_btn: 'Попробовать бесплатно', trial_ok: 'Пробный период активирован',
    buy_cta: 'Купить подписку', renew_cta: 'Продлить подписку',
    method_label: 'Способ оплаты', method_stars: 'Telegram Stars', method_crypto: 'Криптовалюта',
    asset_label: 'Валюта',
    plans_title: 'Тарифы', plans_empty: 'Сейчас нет доступных тарифов.',
    traffic_gb: '{n} ГБ', traffic_unlimited: 'Безлимитный трафик',
    pay: 'Оплатить', pay_plan: 'Оплатить {plan}', quote_loading: 'Загрузка…', not_available: 'Недоступно',
    paid_note: 'Оплата получена. Активация займёт до минуты.',
    crypto_note: 'Оплатите счёт в открывшемся боте. Подписка активируется автоматически примерно через минуту после оплаты.',
    poll_timeout: 'Активация занимает больше времени, чем обычно. Нажмите «Обновить» через минуту.',
    not_yet: 'Пока не активировано. Попробуйте чуть позже.',
    activated: 'Подписка активирована',
    refresh: 'Обновить', dismiss: 'Закрыть',
    invoice_failed: 'Оплата не прошла. Попробуйте ещё раз.',
    guide_title: 'Как подключиться',
    guide_install: 'Установите приложение Happ из {store} кнопкой ниже.',
    guide_copy: 'Скопируйте ссылку для подключения на вкладке «Главная».',
    guide_paste: 'Откройте Happ, нажмите «+» и добавьте ссылку из буфера обмена.',
    guide_connect: 'Нажмите кнопку подключения и разрешите VPN-подключение.',
    download: 'Скачать из {store}',
    support_title: 'Нужна помощь?', support: 'Написать в поддержку',
    ref_title: 'Пригласите друзей',
    ref_text: 'Вы получаете {bonus} за каждого друга, который оплатит подписку, и {pct}% с его платежей на баланс.',
    ref_link_label: 'Ваша пригласительная ссылка',
    share: 'Поделиться',
    ref_invited: 'Приглашено', ref_earned: 'Заработано дней', ref_balance: 'Баланс',
    err_unauthorized: 'Сессия истекла. Откройте приложение заново из бота.',
    err_forbidden: 'Доступ запрещён.',
    err_rate_limited: 'Слишком много запросов. Подождите немного.',
    err_trial_used: 'Вы уже использовали пробный период.',
    err_plan_unavailable: 'Этот тариф недоступен.',
    err_tos_required: 'Сначала примите условия использования.',
    err_payment_unavailable: 'Оплата временно недоступна. Попробуйте позже.',
    err_internal: 'Что-то пошло не так на нашей стороне. Попробуйте позже.',
    err_network: 'Нет соединения. Проверьте интернет и попробуйте снова.',
    err_bad_link: 'Получена некорректная ссылка.',
    err_generic: 'Что-то пошло не так. Попробуйте ещё раз.',
  },
};

const HAPP = {
  windows: { store: 'GitHub', url: 'https://github.com/Happ-proxy' },
  macos: { store: 'GitHub', url: 'https://github.com/Happ-proxy' },
  ios: { store: 'App Store', url: 'https://apps.apple.com/us/app/happ-proxy-utility/id6504287215' },
  android: { store: 'Google Play', url: 'https://play.google.com/store/apps/details?id=com.happproxy' },
};

const KNOWN_ERRORS = new Set([
  'unauthorized', 'forbidden', 'rate_limited', 'trial_used', 'plan_unavailable',
  'tos_required', 'payment_unavailable', 'internal', 'network', 'bad_link',
]);
const STATUS_ERRORS = { 401: 'unauthorized', 403: 'forbidden', 428: 'tos_required', 429: 'rate_limited' };
const THEME_VARS = {
  bg_color: '--bg', secondary_bg_color: '--bg2', section_bg_color: '--section',
  text_color: '--text', hint_color: '--hint', link_color: '--link',
  button_color: '--btn', button_text_color: '--btn-text', destructive_text_color: '--danger',
  section_separator_color: '--sep', accent_text_color: '--accent',
};
const THEME_FALLBACK = { section_bg_color: 'bg_color', accent_text_color: 'link_color' };
const BOT_ID_RE = /^[0-9a-f]{8}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{12}$/i;
const POLL_INTERVAL_MS = 5000;
const POLL_ATTEMPTS = 12;
const TOAST_MS = 4000;

const tg = window.Telegram && window.Telegram.WebApp;
const botUuid = new URLSearchParams(location.search).get('b');

const state = {
  lang: 'en',
  me: null,
  tab: 'home',
  method: 'stars',
  asset: null,
  quote: null,
  quoteSeq: 0,
  paying: false,
  polling: false,
  payBaseline: null,
  qrUrl: null,
  qrFor: null,
  platform: 'windows',
};

let toastTimer = 0;

// ---------- small helpers ----------

const $ = (id) => document.getElementById(id);

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text != null) node.textContent = String(text);
  return node;
}

function t(key, vars) {
  const text = (I18N[state.lang] || I18N.en)[key] ?? I18N.en[key] ?? key;
  if (!vars) return text;
  return text.replace(/\{(\w+)\}/g, (m, name) => (name in vars ? String(vars[name]) : m));
}

function locale() {
  return state.lang === 'ru' ? 'ru-RU' : 'en-US';
}

function plural(base, n) {
  const form = new Intl.PluralRules(locale()).select(Number(n) || 0);
  const dict = I18N[state.lang] || I18N.en;
  const key = `${base}_${form}` in dict ? `${base}_${form}` : `${base}_other`;
  return t(key, { n });
}

function fmtDate(iso) {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '—';
  return new Intl.DateTimeFormat(locale(), { dateStyle: 'long', timeStyle: 'short' }).format(date);
}

function traffic(gb) {
  return Number(gb) > 0 ? t('traffic_gb', { n: gb }) : t('traffic_unlimited');
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function supports(version) {
  return Boolean(tg) && typeof tg.isVersionAtLeast === 'function' && tg.isVersionAtLeast(version);
}

function haptic(kind) {
  if (supports('6.1')) tg.HapticFeedback.notificationOccurred(kind);
}

function detectLang(apiLang) {
  if (apiLang && I18N[apiLang]) return apiLang;
  const user = tg && tg.initDataUnsafe && tg.initDataUnsafe.user;
  const code = (user && user.language_code) || '';
  return code.toLowerCase().startsWith('ru') ? 'ru' : 'en';
}

function detectPlatform() {
  const p = (tg && tg.platform) || '';
  if (p === 'ios') return 'ios';
  if (p.startsWith('android')) return 'android';
  if (p === 'macos' || /Mac OS X/.test(navigator.userAgent)) return 'macos';
  return 'windows';
}

// ---------- links ----------

function safeUrl(raw) {
  try {
    const url = new URL(raw);
    return url.protocol === 'https:' ? url : null;
  } catch {
    return null;
  }
}

function openSafe(raw) {
  const url = safeUrl(raw);
  if (!url) {
    toast(t('err_bad_link'), 'error');
    return false;
  }
  if (url.hostname === 't.me') tg.openTelegramLink(url.href);
  else tg.openLink(url.href);
  return true;
}

// ---------- API ----------

class ApiError extends Error {
  constructor(code, status) {
    super(code);
    this.code = code;
    this.status = status;
  }
}

async function api(path, { method = 'GET', body, as = 'json' } = {}) {
  let res;
  try {
    res = await fetch(path, {
      method,
      headers: {
        Authorization: 'tma ' + tg.initData,
        'X-Bot': botUuid,
        'Content-Type': 'application/json',
      },
      body: body === undefined ? undefined : JSON.stringify(body),
      cache: 'no-store',
      credentials: 'omit',
    });
  } catch {
    throw new ApiError('network', 0);
  }
  if (!res.ok) throw new ApiError(await problemCode(res), res.status);
  return as === 'blob' ? res.blob() : res.json();
}

async function problemCode(res) {
  try {
    const problem = await res.json();
    if (problem && typeof problem.code === 'string') return problem.code;
  } catch {
    // Not problem+json (e.g. a proxy error page): fall back to the HTTP status.
  }
  return STATUS_ERRORS[res.status] || 'generic';
}

function errorText(err) {
  const code = err instanceof ApiError ? err.code : 'generic';
  return t(KNOWN_ERRORS.has(code) ? `err_${code}` : 'err_generic');
}

function handleError(err) {
  toast(errorText(err), 'error');
  haptic('error');
  if (err instanceof ApiError && err.code === 'tos_required') showScreen('tos');
}

// Disables a static button while `fn` runs; reports any failure as a toast.
async function withBusy(button, fn) {
  if (button.disabled) return;
  button.disabled = true;
  button.setAttribute('aria-busy', 'true');
  try {
    await fn();
  } catch (err) {
    handleError(err);
  } finally {
    button.disabled = false;
    button.removeAttribute('aria-busy');
  }
}

// ---------- chrome: toast, theme, screens, tabs ----------

function toast(text, kind = 'info') {
  const node = $('toast');
  node.textContent = text;
  node.dataset.kind = kind;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { node.textContent = ''; }, TOAST_MS);
}

function isColor(value) {
  return typeof value === 'string' && /^#[0-9a-f]{3,8}$/i.test(value);
}

function applyTheme() {
  const root = document.documentElement;
  const params = tg.themeParams || {};
  for (const [key, cssVar] of Object.entries(THEME_VARS)) {
    const value = params[key] || params[THEME_FALLBACK[key]];
    if (isColor(value)) root.style.setProperty(cssVar, value);
    else root.style.removeProperty(cssVar);
  }
  root.dataset.scheme = tg.colorScheme === 'dark' ? 'dark' : 'light';
  if (supports('6.1')) tg.setHeaderColor('secondary_bg_color');
}

function applyI18n() {
  document.documentElement.lang = state.lang;
  for (const node of document.querySelectorAll('[data-i18n]')) node.textContent = t(node.dataset.i18n);
  for (const node of document.querySelectorAll('[data-i18n-label]')) node.setAttribute('aria-label', t(node.dataset.i18nLabel));
  for (const node of document.querySelectorAll('[data-i18n-alt]')) node.alt = t(node.dataset.i18nAlt);
}

function showScreen(name) {
  for (const id of ['loading', 'outside', 'fatal', 'tos', 'app']) $(`screen-${id}`).hidden = id !== name;
  updateBackButton();
}

function switchTab(name) {
  state.tab = name;
  for (const tab of document.querySelectorAll('[role="tab"]')) {
    const active = tab.dataset.view === name;
    tab.setAttribute('aria-selected', String(active));
    tab.tabIndex = active ? 0 : -1;
    $(`view-${tab.dataset.view}`).hidden = !active;
  }
  updateBackButton();
  window.scrollTo(0, 0);
}

function onTabKey(event) {
  const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
  if (!step) return;
  event.preventDefault();
  const tabs = [...document.querySelectorAll('[role="tab"]')];
  const next = tabs[(tabs.indexOf(event.currentTarget) + step + tabs.length) % tabs.length];
  switchTab(next.dataset.view);
  next.focus();
}

function updateBackButton() {
  if (!supports('6.1')) return;
  const show = !$('screen-app').hidden && state.tab !== 'home';
  if (show) tg.BackButton.show();
  else tg.BackButton.hide();
}

// ---------- data loading ----------

async function loadInitial() {
  showScreen('loading');
  try {
    setMe(await api('/api/me'));
  } catch (err) {
    $('fatal-text').textContent = errorText(err);
    showScreen('fatal');
  }
}

async function refreshMe() {
  setMe(await api('/api/me'));
}

function setMe(me) {
  state.me = me;
  const lang = detectLang(me.user && me.user.lang);
  if (lang !== state.lang) {
    state.lang = lang;
    applyI18n();
  }
  if (!me.tos || !me.tos.accepted) {
    showScreen('tos');
    return;
  }
  showScreen('app');
  renderAll();
}

function expiresAt() {
  const sub = state.me && state.me.subscription;
  return sub ? sub.expires_at : null;
}

// ---------- rendering ----------

function renderAll() {
  renderHome();
  renderBuy();
  renderGuide();
  renderReferral();
}

function renderHome() {
  const { subscription: sub, trial } = state.me;
  renderStatus(sub);
  renderConnection(sub);
  const trialOn = Boolean(trial && trial.available);
  $('trial-card').hidden = !trialOn;
  if (trialOn) $('trial-text').textContent = t('trial_text', { days: plural('days', trial.days), gb: trial.traffic_gb });
  $('buy-cta').textContent = t(sub ? 'renew_cta' : 'buy_cta');
}

function renderStatus(sub) {
  let status = 'none';
  let title = t('sub_none');
  let detail = t('sub_none_text');
  if (sub && sub.active) {
    status = 'active';
    title = t('sub_active', { date: fmtDate(sub.expires_at) });
    detail = plural('days_left', sub.days_left);
  } else if (sub) {
    status = 'expired';
    title = t('sub_expired');
    detail = t('sub_expired_text', { date: fmtDate(sub.expires_at) });
  }
  $('sub-card').dataset.status = status;
  $('sub-title').textContent = title;
  $('sub-detail').textContent = detail;
}

function renderConnection(sub) {
  const link = sub && sub.sub_url;
  $('conn-card').hidden = !link;
  if (!link) {
    setQrVisible(false);
    dropQr();
    return;
  }
  $('sub-url').value = link;
  setQrVisible(!$('qr-wrap').hidden);
  if (!$('qr-wrap').hidden && state.qrFor !== link) withBusy($('qr-toggle'), loadQr);
}

function setQrVisible(visible) {
  $('qr-wrap').hidden = !visible;
  const toggle = $('qr-toggle');
  toggle.textContent = t(visible ? 'qr_hide' : 'qr_show');
  toggle.setAttribute('aria-expanded', String(visible));
}

function qrPath() {
  const path = state.me.subscription.qr;
  const sameOrigin = typeof path === 'string' && path.startsWith('/api/') && !path.startsWith('//');
  return sameOrigin ? path : '/api/qr';
}

async function loadQr() {
  const link = state.me.subscription.sub_url;
  try {
    const blob = await api(qrPath(), { as: 'blob' });
    if (!blob.type.startsWith('image/')) throw new ApiError('generic', 0);
    dropQr();
    state.qrUrl = URL.createObjectURL(blob);
    state.qrFor = link;
    $('qr-img').src = state.qrUrl;
  } catch (err) {
    setQrVisible(false);
    throw err;
  }
}

function dropQr() {
  if (state.qrUrl) URL.revokeObjectURL(state.qrUrl);
  state.qrUrl = null;
  state.qrFor = null;
  $('qr-img').removeAttribute('src');
}

function renderBuy() {
  const assets = Array.isArray(state.me.assets) ? state.me.assets : [];
  if (!assets.includes(state.asset)) state.asset = assets[0] || null;
  if (!state.asset) state.method = 'stars';
  $('method-crypto').hidden = assets.length === 0;
  for (const btn of document.querySelectorAll('[data-method]')) {
    btn.setAttribute('aria-pressed', String(btn.dataset.method === state.method));
  }
  $('asset-field').hidden = state.method !== 'crypto';
  const select = $('asset-select');
  select.replaceChildren(...assets.map((asset) => {
    const option = el('option', null, asset);
    option.value = asset;
    return option;
  }));
  select.value = state.asset || '';
  renderPlans();
}

function renderPlans() {
  const plans = Array.isArray(state.me.plans) ? state.me.plans : [];
  $('plan-list').replaceChildren(...plans.map(planItem));
  $('plans-empty').hidden = plans.length > 0;
}

function planItem(plan) {
  const item = el('li', 'card plan');
  const info = el('div', 'plan-info');
  const title = plural('days', plan.days);
  info.append(
    el('strong', 'plan-title', title),
    el('span', 'muted', `${traffic(plan.traffic_gb)} · $${plan.price_usd} · ${plan.stars} ⭐`),
  );
  const { label, enabled } = payButtonState(plan);
  const button = el('button', 'btn primary plan-pay', label);
  button.type = 'button';
  button.disabled = state.paying || !enabled;
  button.setAttribute('aria-label', `${t('pay_plan', { plan: title })}: ${label}`);
  button.addEventListener('click', () => pay(plan.code));
  item.append(info, button);
  return item;
}

function payButtonState(plan) {
  if (state.method === 'stars') return { label: `${plan.stars} ⭐`, enabled: true };
  const quote = state.quote;
  if (!quote || quote.asset !== state.asset) return { label: t('quote_loading'), enabled: false };
  const entry = quote.plans.find((p) => p && p.code === plan.code);
  if (!entry) return { label: t('not_available'), enabled: false };
  return { label: `${entry.amount} ${quote.asset}`, enabled: true };
}

function renderGuide() {
  for (const btn of document.querySelectorAll('[data-platform]')) {
    btn.setAttribute('aria-pressed', String(btn.dataset.platform === state.platform));
  }
  const app = HAPP[state.platform];
  const steps = [t('guide_install', { store: app.store }), t('guide_copy'), t('guide_paste'), t('guide_connect')];
  $('guide-steps').replaceChildren(...steps.map((step) => el('li', null, step)));
  $('guide-download').textContent = t('download', { store: app.store });
  $('support-btn').hidden = !safeUrl(state.me.bot && state.me.bot.support_url);
}

function renderReferral() {
  const ref = state.me.referral;
  $('tab-ref').hidden = !ref;
  if (!ref) return;
  $('ref-text').textContent = t('ref_text', { bonus: plural('days', ref.bonus_days), pct: ref.pct });
  $('ref-link').value = ref.link;
  const stats = [
    [t('ref_invited'), ref.invited],
    [t('ref_earned'), ref.earned_days],
    [t('ref_balance'), `$${ref.balance_usd}`],
  ];
  $('ref-stats').replaceChildren(...stats.map(([label, value]) => {
    const cell = el('div', 'stat');
    cell.append(el('dt', 'muted', label), el('dd', null, value));
    return cell;
  }));
}

// ---------- payments ----------

async function loadQuote() {
  const asset = state.asset;
  const seq = ++state.quoteSeq;
  state.quote = null;
  renderPlans();
  let quote = { asset, plans: [] };
  try {
    const res = await api(`/api/quote?asset=${encodeURIComponent(asset)}`);
    if (Array.isArray(res.plans)) quote.plans = res.plans;
  } catch (err) {
    if (seq === state.quoteSeq) handleError(err);
  }
  if (seq !== state.quoteSeq) return;
  state.quote = quote;
  renderPlans();
}

async function pay(planCode) {
  if (state.paying) return;
  state.paying = true;
  renderPlans();
  try {
    if (state.method === 'stars') await payStars(planCode);
    else await payCrypto(planCode, state.asset);
  } catch (err) {
    handleError(err);
  } finally {
    state.paying = false;
    renderPlans();
  }
}

async function payStars(plan) {
  const { url } = await api('/api/pay/stars', { method: 'POST', body: { plan } });
  if (!safeUrl(url)) throw new ApiError('bad_link', 0);
  tg.openInvoice(url, onInvoiceClosed);
}

function onInvoiceClosed(status) {
  if (status === 'paid') {
    haptic('success');
    showPayNote(t('paid_note'));
    pollActivation();
  } else if (status === 'failed') {
    toast(t('invoice_failed'), 'error');
    haptic('error');
  }
}

async function payCrypto(plan, asset) {
  const { url } = await api('/api/pay/crypto', { method: 'POST', body: { plan, asset } });
  if (openSafe(url)) showPayNote(t('crypto_note'));
}

function showPayNote(text) {
  if ($('pay-note').hidden) state.payBaseline = expiresAt();
  $('pay-note-text').textContent = text;
  $('pay-note').hidden = false;
}

function hidePayNote() {
  $('pay-note').hidden = true;
}

function onActivated() {
  hidePayNote();
  toast(t('activated'), 'success');
  haptic('success');
  switchTab('home');
}

async function pollActivation() {
  if (state.polling) return;
  state.polling = true;
  try {
    for (let i = 0; i < POLL_ATTEMPTS; i += 1) {
      await sleep(POLL_INTERVAL_MS);
      if ($('pay-note').hidden) return;
      try {
        await refreshMe();
      } catch (err) {
        if (err instanceof ApiError && err.code === 'unauthorized') return handleError(err);
        continue;
      }
      if (expiresAt() !== state.payBaseline) return onActivated();
    }
    showPayNote(t('poll_timeout'));
  } finally {
    state.polling = false;
  }
}

async function onPayRefresh() {
  await refreshMe();
  if (expiresAt() !== state.payBaseline) onActivated();
  else toast(t('not_yet'));
}

// ---------- user actions ----------

async function copyText(input) {
  try {
    await navigator.clipboard.writeText(input.value);
    toast(t('copied'), 'success');
    haptic('success');
  } catch {
    input.focus();
    input.select();
    toast(t('copy_manual'));
  }
}

function onToggleQr() {
  const show = $('qr-wrap').hidden;
  setQrVisible(show);
  if (show && state.qrFor !== state.me.subscription.sub_url) withBusy($('qr-toggle'), loadQr);
}

function setMethod(method) {
  if (method === state.method) return;
  state.method = method;
  renderBuy();
  if (method === 'crypto') loadQuote();
}

function setPlatform(platform) {
  state.platform = platform;
  renderGuide();
}

function shareReferral() {
  const link = state.me.referral && state.me.referral.link;
  if (!safeUrl(link)) return toast(t('err_bad_link'), 'error');
  return openSafe(`https://t.me/share/url?url=${encodeURIComponent(link)}`);
}

function bindEvents() {
  const on = (id, fn) => $(id).addEventListener('click', fn);
  for (const tab of document.querySelectorAll('[role="tab"]')) {
    tab.addEventListener('click', () => switchTab(tab.dataset.view));
    tab.addEventListener('keydown', onTabKey);
  }
  for (const btn of document.querySelectorAll('[data-method]')) {
    btn.addEventListener('click', () => setMethod(btn.dataset.method));
  }
  for (const btn of document.querySelectorAll('[data-platform]')) {
    btn.addEventListener('click', () => setPlatform(btn.dataset.platform));
  }
  $('asset-select').addEventListener('change', (event) => {
    state.asset = event.target.value;
    loadQuote();
  });
  on('toast', () => { $('toast').textContent = ''; });
  on('fatal-retry', loadInitial);
  on('tos-open', () => openSafe(state.me.tos.url));
  on('tos-accept', () => withBusy($('tos-accept'), async () => {
    await api('/api/tos', { method: 'POST' });
    await refreshMe();
  }));
  on('sub-copy', () => copyText($('sub-url')));
  on('qr-toggle', onToggleQr);
  on('trial-btn', () => withBusy($('trial-btn'), async () => {
    await api('/api/trial', { method: 'POST' });
    toast(t('trial_ok'), 'success');
    haptic('success');
    await refreshMe();
  }));
  on('buy-cta', () => switchTab('buy'));
  on('pay-refresh', () => withBusy($('pay-refresh'), onPayRefresh));
  on('pay-dismiss', hidePayNote);
  on('guide-download', () => openSafe(HAPP[state.platform].url));
  on('support-btn', () => openSafe(state.me.bot.support_url));
  on('ref-copy', () => copyText($('ref-link')));
  on('ref-share', shareReferral);
}

// ---------- boot ----------

function boot() {
  state.lang = detectLang(null);
  applyI18n();
  if (!tg || !tg.initData || !botUuid || !BOT_ID_RE.test(botUuid)) {
    showScreen('outside');
    return;
  }
  tg.ready();
  tg.expand();
  applyTheme();
  tg.onEvent('themeChanged', applyTheme);
  if (supports('6.1')) tg.BackButton.onClick(() => switchTab('home'));
  state.platform = detectPlatform();
  bindEvents();
  loadInitial();
}

boot();
