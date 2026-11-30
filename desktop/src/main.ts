import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

interface TabInfo {
  id: string;
  title: string;
  url: string;
  isInternal: boolean;
  loading: boolean;
  active: boolean;
  zoom: number;
}

interface BrowserSettings {
  themeMode: "light" | "dark" | "system";
  forceDarkWeb: boolean;
  leftRailCompact: boolean;
  defaultZoom: number;
  showBookmarksBar: boolean;
  searchEngine: "google" | "bing" | "duckduckgo";
  soundAlerts: boolean;
  defaultPinDigits: number;
}

interface BookmarkItem {
  id: string;
  title: string;
  url: string;
  createdAtMs: number;
}

interface HistoryEntry {
  id: string;
  title: string;
  url: string;
  visitedAtMs: number;
}

interface PrefsSnapshot {
  settings: BrowserSettings;
  effectiveTheme: string;
  bookmarks: BookmarkItem[];
  history: HistoryEntry[];
}

interface LanInterfaceInfo {
  name: string;
  ip: string;
  recommended: boolean;
}

interface ActiveSessionInfo {
  sid: string;
  title: string;
  examUrl: string;
  hostIp: string;
  port: number;
  wsUrl: string;
  exitPin: string;
  sessionQrSvg: string;
  exitQrSvg: string;
  startedAtMs: number;
}

type StudentState =
  | "working"
  | "submitted"
  | "exit_requested"
  | "violation"
  | "exited_approved"
  | "exited_offline_pin"
  | "disconnected";

interface StudentRecord {
  clientId: string;
  name: string;
  absen: string;
  state: StudentState;
  violations: number;
  lastViolationReason: string | null;
  formSubmitted: boolean;
  joinedAtMs: number;
  lastSeenMs: number;
  connected: boolean;
}

interface SessionSnapshot {
  active: ActiveSessionInfo | null;
  serverPort: number;
  students: StudentRecord[];
}

interface ProctorAlert {
  kind: "violation" | "exit_request";
  studentName: string;
  absen: string;
  message: string;
}

const SIDEBAR_WIDTH = 380;
const LEFT_RAIL_EXPANDED_WIDTH = 216;
const LEFT_RAIL_COMPACT_WIDTH = 54;
const BASE_CHROME_HEIGHT = 44;
const SITE_INFO_HEIGHT = 44;

const IS_MENU_SURFACE = new URLSearchParams(window.location.search).get("surface") === "menu";
if (IS_MENU_SURFACE) {
  document.documentElement.classList.add("is-menu-surface");
  document.body.classList.add("is-menu-surface");
}

const MINI_EXAMBAT_SVG = `<svg viewBox="0 0 120 120" width="15" height="15" xmlns="http://www.w3.org/2000/svg" aria-hidden="true"><rect x="2" y="2" width="116" height="116" rx="26" fill="#18181B"/><path d="M44 21h27l18 18v44c0 8.5-6.5 15-15 15H46c-8.5 0-15-6.5-15-15V36c0-8.5 6.5-15 13-15z" fill="#FAF9F6"/><path d="M71 21v12.5c0 3 2.5 5.5 5.5 5.5H89L71 21z" fill="#EA580C"/><path d="M30 61C12 73 14 96 39 99c28 3 62-17 69-42 5-16-3-26-18-27 10 5 13 14 8 25-7 17-34 33-57 33-18 0-22-11-11-27z" fill="#EA580C"/></svg>`;
const TAB_SETTINGS_SVG = `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.08a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.08a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>`;
const TAB_HISTORY_SVG = `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l3 2"/></svg>`;
const FALLBACK_GLOBE_SVG = `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></svg>`;
const TAB_SPINNER_SVG = `<svg class="tab-spinner" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true"><path d="M12 3a9 9 0 0 1 9 9"/></svg>`;

let tabs: TabInfo[] = [];
let lanIps: LanInterfaceInfo[] = [];
let snapshot: SessionSnapshot = { active: null, serverPort: 8787, students: [] };
let prefs: PrefsSnapshot = {
  settings: {
    themeMode: "light",
    forceDarkWeb: true,
    leftRailCompact: false,
    defaultZoom: 1.0,
    showBookmarksBar: true,
    searchEngine: "google",
    soundAlerts: true,
    defaultPinDigits: 6,
  },
  effectiveTheme: "light",
  bookmarks: [],
  history: [],
};

let sidebarVisible = true;
let siteInfoOpen = false;
let browserMenuOpen = false;
let lastMenuClosedAtMs = 0;
let suppressNextMenuOpen = false;
let projectorMode: "session" | "exit" | null = null;
let projectorTriggerEl: HTMLElement | null = null;
let pinVisible = false;
let confirmWipeArmed = false;

const $ = <T extends HTMLElement>(id: string): T => document.getElementById(id) as T;

const topNavToolbar = $<HTMLElement>("topNavToolbar");
const leftTabsSidebar = $<HTMLElement>("leftTabsSidebar");
const btnToggleLeftRail = $<HTMLButtonElement>("btnToggleLeftRail");
const tabCountBadge = $<HTMLSpanElement>("tabCountBadge");
const tabsContainer = $<HTMLDivElement>("tabsContainer");
const omniboxForm = $<HTMLFormElement>("omniboxForm");
const omniboxInput = $<HTMLInputElement>("omniboxInput");
const btnSiteInfo = $<HTMLButtonElement>("btnSiteInfo");
const iconSiteLock = $("iconSiteLock");
const iconSiteInternal = $("iconSiteInternal");
const btnBookmarkStar = $<HTMLButtonElement>("btnBookmarkStar");
const iconStarOutline = $("iconStarOutline");
const iconStarFilled = $("iconStarFilled");

const bookmarksBar = $<HTMLDivElement>("bookmarksBar");
const bookmarksBarList = $<HTMLDivElement>("bookmarksBarList");
const bookmarksBarEmpty = $<HTMLSpanElement>("bookmarksBarEmpty");

const siteInfoBar = $<HTMLDivElement>("siteInfoBar");
const siteInfoSecurity = $<HTMLElement>("siteInfoSecurity");
const siteInfoTitle = $<HTMLSpanElement>("siteInfoTitle");
const siteInfoUrl = $<HTMLSpanElement>("siteInfoUrl");
const btnCopySiteUrl = $<HTMLButtonElement>("btnCopySiteUrl");
const btnCloseSiteInfo = $<HTMLButtonElement>("btnCloseSiteInfo");

const btnNewTab = $<HTMLButtonElement>("btnNewTab");
const btnBack = $<HTMLButtonElement>("btnBack");
const btnForward = $<HTMLButtonElement>("btnForward");
const btnReload = $<HTMLButtonElement>("btnReload");
const btnHome = $<HTMLButtonElement>("btnHome");
const btnUseCurrentUrl = $<HTMLButtonElement>("btnUseCurrentUrl");
const btnToggleSidebar = $<HTMLButtonElement>("btnToggleSidebar");
const btnBrowserMenu = $<HTMLButtonElement>("btnBrowserMenu");
const browserMenuPopover = $<HTMLDivElement>("browserMenuPopover");
const btnWinMinimize = $<HTMLButtonElement>("btnWinMinimize");
const btnWinMaximize = $<HTMLButtonElement>("btnWinMaximize");
const iconWinMax = $("iconWinMax");
const iconWinRestore = $("iconWinRestore");
const btnWinClose = $<HTMLButtonElement>("btnWinClose");

const menuNewTab = $<HTMLButtonElement>("menuNewTab");
const menuOpenHistory = $<HTMLButtonElement>("menuOpenHistory");
const menuToggleBookmarksBar = $<HTMLButtonElement>("menuToggleBookmarksBar");
const menuBookmarksStatus = $<HTMLSpanElement>("menuBookmarksStatus");
const menuOpenDownloads = $<HTMLButtonElement>("menuOpenDownloads");
const btnMenuZoomOut = $<HTMLButtonElement>("btnMenuZoomOut");
const btnMenuZoomIn = $<HTMLButtonElement>("btnMenuZoomIn");
const btnMenuZoomReset = $<HTMLButtonElement>("btnMenuZoomReset");
const menuZoomReadout = $<HTMLSpanElement>("menuZoomReadout");
const menuClearSiteCache = $<HTMLButtonElement>("menuClearSiteCache");
const menuOpenSettings = $<HTMLButtonElement>("menuOpenSettings");

const homeCanvas = $<HTMLElement>("homeCanvas");
const historyCanvas = $<HTMLElement>("historyCanvas");
const settingsCanvas = $<HTMLElement>("settingsCanvas");

const btnClearAllHistory = $<HTMLButtonElement>("btnClearAllHistory");
const inputHistorySearch = $<HTMLInputElement>("inputHistorySearch");
const historyEmpty = $<HTMLDivElement>("historyEmpty");
const historyList = $<HTMLUListElement>("historyList");

const settingsToast = $<HTMLDivElement>("settingsToast");
const setCheckForceDarkWeb = $<HTMLInputElement>("setCheckForceDarkWeb");
const setSelectDefaultZoom = $<HTMLSelectElement>("setSelectDefaultZoom");
const setCheckBookmarksBar = $<HTMLInputElement>("setCheckBookmarksBar");
const btnSetClearSiteCache = $<HTMLButtonElement>("btnSetClearSiteCache");
const btnSetClearAllData = $<HTMLButtonElement>("btnSetClearAllData");
const setSelectSearchEngine = $<HTMLSelectElement>("setSelectSearchEngine");
const btnSetOpenDownloads = $<HTMLButtonElement>("btnSetOpenDownloads");
const formAddBookmark = $<HTMLFormElement>("formAddBookmark");
const inputBmTitle = $<HTMLInputElement>("inputBmTitle");
const inputBmUrl = $<HTMLInputElement>("inputBmUrl");
const settingsBookmarksList = $<HTMLUListElement>("settingsBookmarksList");
const setSelectPinDigits = $<HTMLSelectElement>("setSelectPinDigits");
const setCheckSoundAlerts = $<HTMLInputElement>("setCheckSoundAlerts");

const proctorSidebar = $<HTMLElement>("proctorSidebar");
const tabBtnSession = $<HTMLButtonElement>("tabBtnSession");
const tabBtnRoster = $<HTMLButtonElement>("tabBtnRoster");
const rosterCountBadge = $<HTMLSpanElement>("rosterCountBadge");
const panelSession = $<HTMLElement>("panelSession");
const panelRoster = $<HTMLElement>("panelRoster");
const btnToggleSound = $<HTMLButtonElement>("btnToggleSound");
const iconSoundOn = $("iconSoundOn");
const iconSoundOff = $("iconSoundOff");

const liveAlertBanner = $<HTMLDivElement>("liveAlertBanner");
const liveAlertText = $<HTMLSpanElement>("liveAlertText");
const btnDismissAlert = $<HTMLButtonElement>("btnDismissAlert");

const sessionErrorSummary = $<HTMLDivElement>("sessionErrorSummary");
const sessionForm = $<HTMLFormElement>("sessionForm");
const inputTitle = $<HTMLInputElement>("inputTitle");
const inputExamUrl = $<HTMLInputElement>("inputExamUrl");
const selectHostIp = $<HTMLSelectElement>("selectHostIp");
const btnRefreshIps = $<HTMLButtonElement>("btnRefreshIps");
const lanPortDisplay = $<HTMLSpanElement>("lanPortDisplay");
const homeLanReadout = $<HTMLSpanElement>("homeLanReadout");
const inputCustomPin = $<HTMLInputElement>("inputCustomPin");
const btnStartSession = $<HTMLButtonElement>("btnStartSession");

const activeSessionBox = $<HTMLDivElement>("activeSessionBox");
const activeSessionTitle = $<HTMLHeadingElement>("activeSessionTitle");
const activeSessionSid = $<HTMLElement>("activeSessionSid");
const activeQrPreview = $<HTMLDivElement>("activeQrPreview");
const btnOpenProjectorSession = $<HTMLButtonElement>("btnOpenProjectorSession");
const btnOpenProjectorExit = $<HTMLButtonElement>("btnOpenProjectorExit");
const activePinValue = $<HTMLDivElement>("activePinValue");
const btnTogglePin = $<HTMLButtonElement>("btnTogglePin");
const selectActiveHostIp = $<HTMLSelectElement>("selectActiveHostIp");
const activeWsUrl = $<HTMLParagraphElement>("activeWsUrl");
const activeExamUrl = $<HTMLParagraphElement>("activeExamUrl");
const btnStopSession = $<HTMLButtonElement>("btnStopSession");

const statTotal = $<HTMLElement>("statTotal");
const statExitReq = $<HTMLElement>("statExitReq");
const statViolations = $<HTMLElement>("statViolations");
const btnApproveAll = $<HTMLButtonElement>("btnApproveAll");
const btnExportCsv = $<HTMLButtonElement>("btnExportCsv");
const rosterFeedback = $<HTMLDivElement>("rosterFeedback");
const rosterEmpty = $<HTMLDivElement>("rosterEmpty");
const rosterEmptyDesc = $<HTMLParagraphElement>("rosterEmptyDesc");
const rosterList = $<HTMLUListElement>("rosterList");

const projectorModal = $<HTMLDivElement>("projectorModal");
const projectorTitle = $<HTMLHeadingElement>("projectorTitle");
const projectorSubtitle = $<HTMLParagraphElement>("projectorSubtitle");
const projectorQrPlate = $<HTMLDivElement>("projectorQrPlate");
const projectorSid = $<HTMLElement>("projectorSid");
const projectorPinBlock = $<HTMLDivElement>("projectorPinBlock");
const projectorPin = $<HTMLElement>("projectorPin");
const projectorWs = $<HTMLElement>("projectorWs");
const projectorInstruction = $<HTMLParagraphElement>("projectorInstruction");
const btnProjSessionMode = $<HTMLButtonElement>("btnProjSessionMode");
const btnProjExitMode = $<HTMLButtonElement>("btnProjExitMode");
const btnCloseProjector = $<HTMLButtonElement>("btnCloseProjector");

// ---------------------------------------------------------------------------
// Layout Sync with Native Child WebView2
// ---------------------------------------------------------------------------

async function syncViewportLayout(): Promise<void> {
  if (IS_MENU_SURFACE) return;
  const topInset = BASE_CHROME_HEIGHT + (siteInfoOpen ? SITE_INFO_HEIGHT : 0);
  const leftInset = prefs.settings.leftRailCompact
    ? LEFT_RAIL_COMPACT_WIDTH
    : LEFT_RAIL_EXPANDED_WIDTH;
  const hideContent = projectorMode !== null;

  try {
    await invoke("set_viewport_layout", {
      topInset,
      leftInset,
      rightInset: sidebarVisible ? SIDEBAR_WIDTH : 0,
      hideContent,
    });
  } catch (err) {
    console.error("Gagal menyinkronkan viewport:", err);
  }
}

// ---------------------------------------------------------------------------
// Audio Chime for Teacher Alerts
// ---------------------------------------------------------------------------

function playTeacherChime(kind: "violation" | "exit_request"): void {
  if (!prefs.settings.soundAlerts) return;
  try {
    const AudioCtx =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    const ctx = new AudioCtx();
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.connect(gain);
    gain.connect(ctx.destination);

    const now = ctx.currentTime;
    if (kind === "violation") {
      osc.type = "sawtooth";
      osc.frequency.setValueAtTime(880, now);
      osc.frequency.setValueAtTime(620, now + 0.14);
      osc.frequency.setValueAtTime(880, now + 0.28);
      gain.gain.setValueAtTime(0.14, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.45);
      osc.start(now);
      osc.stop(now + 0.46);
    } else {
      osc.type = "sine";
      osc.frequency.setValueAtTime(587.33, now);
      osc.frequency.setValueAtTime(783.99, now + 0.12);
      gain.gain.setValueAtTime(0.11, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.3);
      osc.start(now);
      osc.stop(now + 0.31);
    }
    setTimeout(() => void ctx.close(), 600);
  } catch {
    // Ignore audio context block before user gesture
  }
}

// ---------------------------------------------------------------------------
// Global Theme, Settings, Bookmarks & History UI
// ---------------------------------------------------------------------------

function applyEffectiveTheme(eff: string): void {
  const normalized = eff === "dark" ? "dark" : "light";
  document.documentElement.setAttribute("data-theme", normalized);
}

function showSettingsNotice(msg: string): void {
  settingsToast.textContent = msg;
  settingsToast.hidden = false;
  setTimeout(() => {
    settingsToast.hidden = true;
  }, 4500);
}

async function saveSettingsPatch(patch: Partial<BrowserSettings>): Promise<void> {
  const next: BrowserSettings = { ...prefs.settings, ...patch };
  prefs = await invoke<PrefsSnapshot>("update_browser_settings", { settings: next });
  renderPrefsState();
  if (!IS_MENU_SURFACE) {
    await syncViewportLayout();
  }
}

function renderPrefsState(): void {
  applyEffectiveTheme(prefs.effectiveTheme);

  const s = prefs.settings;
  leftTabsSidebar.classList.toggle("is-compact", s.leftRailCompact);
  btnToggleLeftRail.classList.toggle("is-expanded", !s.leftRailCompact);
  btnToggleLeftRail.setAttribute("aria-expanded", String(!s.leftRailCompact));
  btnToggleSidebar.classList.toggle("is-active", sidebarVisible);

  bookmarksBar.hidden = !s.showBookmarksBar;
  menuBookmarksStatus.textContent = s.showBookmarksBar ? "Aktif" : "Nonaktif";
  setCheckForceDarkWeb.checked = s.forceDarkWeb;
  setCheckBookmarksBar.checked = s.showBookmarksBar;
  setSelectDefaultZoom.value = String(s.defaultZoom);
  setSelectSearchEngine.value = s.searchEngine;
  setSelectPinDigits.value = String(s.defaultPinDigits);
  setCheckSoundAlerts.checked = s.soundAlerts;

  btnToggleSound.setAttribute("aria-pressed", String(s.soundAlerts));
  btnToggleSound.title = s.soundAlerts ? "Suara notifikasi aktif" : "Suara notifikasi nonaktif";
  iconSoundOn.toggleAttribute("hidden", !s.soundAlerts);
  iconSoundOff.toggleAttribute("hidden", s.soundAlerts);

  const engineLabel =
    s.searchEngine === "bing"
      ? "Bing"
      : s.searchEngine === "duckduckgo"
        ? "DuckDuckGo"
        : "Google";
  omniboxInput.placeholder = `Ketik alamat Google Form, web kuis, atau cari di ${engineLabel} (Ctrl+L)`;
  inputCustomPin.placeholder = `Kosongkan untuk acak ${s.defaultPinDigits} digit otomatis`;

  document.querySelectorAll<HTMLButtonElement>("[data-set-theme]").forEach((btn) => {
    const isMatch = btn.dataset.setTheme === s.themeMode;
    btn.classList.toggle("active", isMatch);
    btn.classList.toggle("is-selected", isMatch && btn.classList.contains("btn"));
    btn.setAttribute("aria-pressed", String(isMatch));
  });

  renderBookmarks();
  renderHistory();
  updateBookmarkStarUI(tabs.find((t) => t.active));
}

function createFaviconNode(url: string): HTMLElement {
  const slot = document.createElement("span");
  slot.className = "tab-icon-slot";
  const favUrl = buildFaviconUrl(url);
  if (favUrl) {
    const img = document.createElement("img");
    img.className = "tab-favicon";
    img.src = favUrl;
    img.alt = "";
    img.width = 15;
    img.height = 15;
    img.addEventListener("error", () => {
      slot.innerHTML = FALLBACK_GLOBE_SVG;
    });
    slot.appendChild(img);
  } else {
    slot.innerHTML = FALLBACK_GLOBE_SVG;
  }
  return slot;
}

function renderBookmarks(): void {
  bookmarksBarList.innerHTML = "";
  settingsBookmarksList.innerHTML = "";
  bookmarksBarEmpty.hidden = prefs.bookmarks.length > 0;

  for (const bm of prefs.bookmarks) {
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = "bookmark-chip";
    chip.title = `${bm.title}\n${bm.url}`;
    const icon = createFaviconNode(bm.url);
    const label = document.createElement("span");
    label.className = "bookmark-chip-title";
    label.textContent = bm.title;
    chip.append(icon, label);
    chip.addEventListener("click", () => {
      void invoke("navigate_tab", { input: bm.url });
    });
    bookmarksBarList.appendChild(chip);

    // Settings Bookmark Management Row
    const li = document.createElement("li");
    li.className = "data-row";
    const main = document.createElement("div");
    main.className = "data-row-main";
    const textWrap = document.createElement("div");
    textWrap.className = "data-row-text";
    const tEl = document.createElement("span");
    tEl.className = "data-row-title";
    tEl.textContent = bm.title;
    const uEl = document.createElement("span");
    uEl.className = "data-row-meta mono";
    uEl.textContent = bm.url;
    textWrap.append(tEl, uEl);
    main.append(createFaviconNode(bm.url), textWrap);

    const actions = document.createElement("div");
    actions.className = "data-row-actions";
    const openBtn = document.createElement("button");
    openBtn.type = "button";
    openBtn.className = "btn btn-secondary btn-compact";
    openBtn.textContent = "Buka";
    openBtn.addEventListener("click", () => {
      void invoke("create_tab", { url: bm.url, activate: true });
    });

    const delBtn = document.createElement("button");
    delBtn.type = "button";
    delBtn.className = "btn btn-secondary btn-compact";
    delBtn.textContent = "Hapus";
    delBtn.addEventListener("click", async () => {
      prefs.bookmarks = await invoke<BookmarkItem[]>("remove_bookmark", { id: bm.id });
      renderBookmarks();
      updateBookmarkStarUI(tabs.find((t) => t.active));
    });

    actions.append(openBtn, delBtn);
    li.append(main, actions);
    settingsBookmarksList.appendChild(li);
  }
}

function formatVisitTime(ms: number): string {
  try {
    return new Date(ms).toLocaleString("id-ID", {
      day: "2-digit",
      month: "short",
      hour: "2-digit",
      minute: "2-digit",
    });
  } catch {
    return "";
  }
}

function renderHistory(): void {
  const query = inputHistorySearch.value.trim().toLowerCase();
  const filtered = query
    ? prefs.history.filter(
        (h) => h.title.toLowerCase().includes(query) || h.url.toLowerCase().includes(query)
      )
    : prefs.history;

  btnClearAllHistory.disabled = prefs.history.length === 0;
  if (filtered.length === 0) {
    historyEmpty.hidden = false;
    historyList.hidden = true;
    historyList.innerHTML = "";
    return;
  }

  historyEmpty.hidden = true;
  historyList.hidden = false;
  historyList.innerHTML = "";

  for (const item of filtered) {
    const li = document.createElement("li");
    li.className = "data-row";

    const main = document.createElement("div");
    main.className = "data-row-main";
    const textWrap = document.createElement("div");
    textWrap.className = "data-row-text";
    const titleEl = document.createElement("span");
    titleEl.className = "data-row-title";
    titleEl.textContent = item.title;
    const metaEl = document.createElement("span");
    metaEl.className = "data-row-meta";
    metaEl.textContent = `${formatVisitTime(item.visitedAtMs)} | ${item.url}`;
    textWrap.append(titleEl, metaEl);
    main.append(createFaviconNode(item.url), textWrap);

    const actions = document.createElement("div");
    actions.className = "data-row-actions";

    const openBtn = document.createElement("button");
    openBtn.type = "button";
    openBtn.className = "btn btn-secondary btn-compact";
    openBtn.textContent = "Buka";
    openBtn.addEventListener("click", () => {
      void invoke("create_tab", { url: item.url, activate: true });
    });

    const useExamBtn = document.createElement("button");
    useExamBtn.type = "button";
    useExamBtn.className = "btn btn-secondary btn-compact";
    useExamBtn.textContent = "Jadikan Link Ujian";
    useExamBtn.addEventListener("click", () => {
      fillExamFormFromPage(item.title, item.url);
    });

    const delBtn = document.createElement("button");
    delBtn.type = "button";
    delBtn.className = "icon-btn";
    delBtn.setAttribute("aria-label", `Hapus riwayat ${item.title}`);
    delBtn.innerHTML = `<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M18 6L6 18M6 6l12 12"/></svg>`;
    delBtn.addEventListener("click", async () => {
      prefs.history = await invoke<HistoryEntry[]>("delete_history_item", { id: item.id });
      renderHistory();
    });

    actions.append(openBtn, useExamBtn, delBtn);
    li.append(main, actions);
    historyList.appendChild(li);
  }
}

// ---------------------------------------------------------------------------
// Chrome-Style Browser Tabs, Favicons & Site Info Bar
// ---------------------------------------------------------------------------

function buildFaviconUrl(pageUrl: string): string | null {
  try {
    const parsed = new URL(pageUrl);
    if (parsed.protocol === "http:" || parsed.protocol === "https:") {
      return `https://www.google.com/s2/favicons?sz=32&domain_url=${encodeURIComponent(parsed.origin)}`;
    }
  } catch {
    // ignore malformed URL
  }
  return null;
}

function updateBookmarkStarUI(activeTab: TabInfo | undefined): void {
  if (!activeTab || activeTab.isInternal) {
    btnBookmarkStar.disabled = true;
    btnBookmarkStar.classList.remove("is-bookmarked");
    btnBookmarkStar.setAttribute("aria-pressed", "false");
    iconStarOutline.toggleAttribute("hidden", false);
    iconStarFilled.toggleAttribute("hidden", true);
    return;
  }

  btnBookmarkStar.disabled = false;
  const saved = prefs.bookmarks.some((b) => b.url === activeTab.url);
  btnBookmarkStar.classList.toggle("is-bookmarked", saved);
  btnBookmarkStar.setAttribute("aria-pressed", String(saved));
  btnBookmarkStar.title = saved ? "Hapus dari Bookmark (Ctrl+D)" : "Simpan ke Bookmark (Ctrl+D)";
  iconStarOutline.toggleAttribute("hidden", saved);
  iconStarFilled.toggleAttribute("hidden", !saved);
}

function updateSiteInfoUI(activeTab: TabInfo | undefined): void {
  const zoomPct = Math.round(((activeTab?.zoom ?? prefs.settings.defaultZoom) || 1) * 100);
  menuZoomReadout.textContent = `${zoomPct}%`;

  if (!activeTab || activeTab.isInternal) {
    const internalUrl = activeTab?.url || "cbt://home";
    homeCanvas.hidden = internalUrl !== "cbt://home";
    historyCanvas.hidden = internalUrl !== "cbt://history";
    settingsCanvas.hidden = internalUrl !== "cbt://settings";

    iconSiteLock.toggleAttribute("hidden", true);
    iconSiteInternal.toggleAttribute("hidden", false);
    btnSiteInfo.classList.remove("is-secure");
    siteInfoSecurity.textContent = "Halaman Internal eXambat";
    siteInfoSecurity.classList.remove("is-https");
    siteInfoTitle.textContent = activeTab?.title || "Beranda Guru";
    siteInfoUrl.textContent = internalUrl;
    btnCopySiteUrl.disabled = true;
    return;
  }

  // Hide all internal canvases while external child WebView2 is active
  homeCanvas.hidden = true;
  historyCanvas.hidden = true;
  settingsCanvas.hidden = true;

  const isHttps = activeTab.url.startsWith("https://");
  iconSiteLock.toggleAttribute("hidden", !isHttps);
  iconSiteInternal.toggleAttribute("hidden", isHttps);
  btnSiteInfo.classList.toggle("is-secure", isHttps);

  siteInfoSecurity.textContent = isHttps ? "Koneksi Aman (HTTPS)" : "Koneksi HTTP Lokal";
  siteInfoSecurity.classList.toggle("is-https", isHttps);
  siteInfoTitle.textContent = activeTab.title;
  siteInfoUrl.textContent = activeTab.url;
  btnCopySiteUrl.disabled = false;
}

function renderTabs(): void {
  tabsContainer.innerHTML = "";
  tabCountBadge.textContent = String(tabs.length);
  const activeTab = tabs.find((t) => t.active);

  for (const tab of tabs) {
    const el = document.createElement("div");
    el.className = `browser-tab${tab.active ? " active" : ""}`;
    el.setAttribute("role", "tab");
    el.setAttribute("aria-selected", String(tab.active));
    el.tabIndex = tab.active ? 0 : -1;
    el.title = tab.isInternal ? tab.title : `${tab.title}\n${tab.url}`;

    const iconSlot = document.createElement("span");
    iconSlot.className = "tab-icon-slot";
    if (tab.loading) {
      iconSlot.innerHTML = TAB_SPINNER_SVG;
    } else if (tab.isInternal) {
      if (tab.url === "cbt://settings") {
        iconSlot.innerHTML = TAB_SETTINGS_SVG;
      } else if (tab.url === "cbt://history") {
        iconSlot.innerHTML = TAB_HISTORY_SVG;
      } else {
        iconSlot.innerHTML = MINI_EXAMBAT_SVG;
      }
    } else {
      iconSlot.replaceWith(createFaviconNode(tab.url));
    }

    const finalIcon =
      !tab.loading && !tab.isInternal ? createFaviconNode(tab.url) : iconSlot;

    const titleSpan = document.createElement("span");
    titleSpan.className = "tab-title";
    titleSpan.textContent = tab.title;

    const closeBtn = document.createElement("button");
    closeBtn.type = "button";
    closeBtn.className = "tab-close-btn";
    closeBtn.setAttribute("aria-label", `Tutup tab ${tab.title}`);
    closeBtn.innerHTML = `<svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M18 6L6 18M6 6l12 12"/></svg>`;
    closeBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      void invoke("close_tab", { tabId: tab.id });
    });

    el.addEventListener("click", () => {
      void invoke("activate_tab", { tabId: tab.id });
    });
    el.addEventListener("auxclick", (e) => {
      if (e.button === 1) {
        e.preventDefault();
        void invoke("close_tab", { tabId: tab.id });
      }
    });
    el.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        void invoke("activate_tab", { tabId: tab.id });
      }
    });

    el.append(finalIcon, titleSpan, closeBtn);
    tabsContainer.appendChild(el);
  }

  if (activeTab && document.activeElement !== omniboxInput) {
    omniboxInput.value =
      activeTab.url === "cbt://home" ? "" : activeTab.url;
  }
  btnUseCurrentUrl.disabled = !activeTab || activeTab.isInternal;
  updateSiteInfoUI(activeTab);
  updateBookmarkStarUI(activeTab);
}

// ---------------------------------------------------------------------------
// LAN Interfaces & Session Rendering
// ---------------------------------------------------------------------------

function populateIpSelect(selectEl: HTMLSelectElement, currentIp?: string): void {
  const prev = currentIp || selectEl.value;
  selectEl.innerHTML = "";
  for (const iface of lanIps) {
    const opt = document.createElement("option");
    opt.value = iface.ip;
    opt.textContent = `${iface.ip} (${iface.name})${iface.recommended ? " [Disarankan]" : ""}`;
    selectEl.appendChild(opt);
  }
  if (prev && lanIps.some((i) => i.ip === prev)) {
    selectEl.value = prev;
  } else if (lanIps.length > 0) {
    selectEl.value = lanIps[0].ip;
  }
}

async function refreshLanIps(): Promise<void> {
  try {
    lanIps = await invoke<LanInterfaceInfo[]>("list_lan_ips");
    populateIpSelect(selectHostIp);
    populateIpSelect(selectActiveHostIp, snapshot.active?.hostIp);
    updateHomeLanReadout();
  } catch (err) {
    showSessionError(`Gagal membaca alamat jaringan lokal: ${String(err)}`);
  }
}

function updateHomeLanReadout(): void {
  const ip = snapshot.active?.hostIp || selectHostIp.value || lanIps[0]?.ip || "127.0.0.1";
  homeLanReadout.textContent = `ws://${ip}:${snapshot.serverPort}/ws`;
}

function showSessionError(message: string | null): void {
  if (!message) {
    sessionErrorSummary.hidden = true;
    sessionErrorSummary.textContent = "";
    return;
  }
  sessionErrorSummary.textContent = message;
  sessionErrorSummary.hidden = false;
  sessionErrorSummary.focus();
}

function fillExamFormFromPage(title: string, url: string): void {
  inputExamUrl.value = url;
  if (!inputTitle.value.trim() && title) {
    inputTitle.value = title.slice(0, 72);
  }
  if (!sidebarVisible) {
    sidebarVisible = true;
    proctorSidebar.classList.remove("collapsed");
    btnToggleSidebar.setAttribute("aria-expanded", "true");
    btnToggleSidebar.classList.add("is-active");
    void syncViewportLayout();
  }
  selectSidebarTab("session");
  showSessionError(null);
  inputTitle.focus();
}

function renderSessionAndRoster(): void {
  lanPortDisplay.textContent = String(snapshot.serverPort);
  updateHomeLanReadout();

  const active = snapshot.active;
  if (active) {
    sessionForm.hidden = true;
    activeSessionBox.hidden = false;
    activeSessionTitle.textContent = active.title;
    activeSessionSid.textContent = active.sid;
    activeQrPreview.innerHTML = active.sessionQrSvg;
    activePinValue.textContent = pinVisible ? active.exitPin : "******";
    btnTogglePin.textContent = pinVisible ? "Sembunyikan" : "Tampilkan";
    btnTogglePin.setAttribute("aria-pressed", String(pinVisible));
    populateIpSelect(selectActiveHostIp, active.hostIp);
    activeWsUrl.textContent = active.wsUrl;
    activeExamUrl.textContent = active.examUrl;
  } else {
    sessionForm.hidden = false;
    activeSessionBox.hidden = true;
    if (projectorMode !== null) {
      closeProjectorModal();
    }
  }

  if (projectorMode !== null && active) {
    renderProjectorContent(active, projectorMode);
  }

  const students = snapshot.students;
  const exitReqs = students.filter((s) => s.state === "exit_requested").length;
  const totalViolations = students.reduce((acc, s) => acc + s.violations, 0);
  const violationActive = students.some((s) => s.state === "violation");

  statTotal.textContent = String(students.length);
  statExitReq.textContent = String(exitReqs);
  statViolations.textContent = String(totalViolations);

  if (students.length > 0) {
    rosterCountBadge.hidden = false;
    rosterCountBadge.textContent = String(students.length);
    rosterCountBadge.classList.toggle("has-alert", violationActive || exitReqs > 0);
  } else {
    rosterCountBadge.hidden = true;
  }

  const hasConnectedOrActive = students.some(
    (s) => s.state !== "exited_approved" && s.state !== "exited_offline_pin"
  );
  btnApproveAll.disabled = !active || !hasConnectedOrActive;
  btnExportCsv.disabled = students.length === 0;

  if (students.length === 0) {
    rosterEmpty.hidden = false;
    rosterList.hidden = true;
    rosterEmptyDesc.textContent = active
      ? "Sesi sudah aktif. Minta siswa memindai QR Sesi di layar guru pada jaringan Wi-Fi atau Hotspot yang sama."
      : "Mulai sesi di tab Sesi dan QR, lalu minta siswa memindai QR Sesi pada jaringan Wi-Fi atau Hotspot yang sama.";
    return;
  }

  rosterEmpty.hidden = true;
  rosterList.hidden = false;
  rosterList.innerHTML = "";

  for (const s of students) {
    const li = document.createElement("li");
    li.className = "student-card";
    if (s.state === "violation") li.classList.add("is-violation");
    if (s.state === "exit_requested") li.classList.add("is-exit-req");

    const top = document.createElement("div");
    top.className = "student-top";

    const ident = document.createElement("div");
    ident.className = "student-ident";

    const absenSpan = document.createElement("span");
    absenSpan.className = "student-absen mono";
    absenSpan.textContent = `#${s.absen}`;

    const nameSpan = document.createElement("span");
    nameSpan.className = "student-name";
    nameSpan.textContent = s.name;
    nameSpan.title = `${s.name} (Absen ${s.absen})`;

    ident.append(absenSpan, nameSpan);

    const statusBadge = document.createElement("span");
    statusBadge.className = `student-status ${statusClass(s.state)}`;
    statusBadge.textContent = statusLabel(s.state);

    top.append(ident, statusBadge);
    li.appendChild(top);

    const details: string[] = [];
    if (s.formSubmitted) details.push("Kuis selesai terkirim");
    if (s.violations > 0) {
      details.push(
        `Pelanggaran ${s.violations}x${s.lastViolationReason ? ` (${s.lastViolationReason})` : ""}`
      );
    }
    if (!s.connected && s.state !== "exited_approved" && s.state !== "exited_offline_pin") {
      details.push("Koneksi LAN terputus (dapat pakai PIN/QR offline)");
    }

    if (details.length > 0) {
      const p = document.createElement("p");
      p.className = "student-detail";
      p.textContent = details.join(" | ");
      li.appendChild(p);
    }

    if (s.state === "exit_requested") {
      const actions = document.createElement("div");
      actions.className = "student-actions";

      const approveBtn = document.createElement("button");
      approveBtn.type = "button";
      approveBtn.className = "btn btn-success";
      approveBtn.textContent = "Izinkan Keluar";
      approveBtn.addEventListener("click", () => {
        void invoke<SessionSnapshot>("approve_student_exit", { clientId: s.clientId }).then(
          (next) => {
            snapshot = next;
            renderSessionAndRoster();
          }
        );
      });

      const denyBtn = document.createElement("button");
      denyBtn.type = "button";
      denyBtn.className = "btn btn-secondary";
      denyBtn.textContent = "Tolak";
      denyBtn.addEventListener("click", () => {
        void invoke<SessionSnapshot>("deny_student_exit", { clientId: s.clientId }).then((next) => {
          snapshot = next;
          renderSessionAndRoster();
        });
      });

      actions.append(approveBtn, denyBtn);
      li.appendChild(actions);
    } else if (
      s.connected &&
      s.state !== "exited_approved" &&
      s.state !== "exited_offline_pin"
    ) {
      const actions = document.createElement("div");
      actions.className = "student-actions";

      const forceUnlockBtn = document.createElement("button");
      forceUnlockBtn.type = "button";
      forceUnlockBtn.className = "btn btn-secondary";
      forceUnlockBtn.textContent = "Buka Kunci Sekarang";
      forceUnlockBtn.addEventListener("click", () => {
        void invoke<SessionSnapshot>("approve_student_exit", { clientId: s.clientId }).then(
          (next) => {
            snapshot = next;
            renderSessionAndRoster();
          }
        );
      });

      actions.appendChild(forceUnlockBtn);
      li.appendChild(actions);
    }

    rosterList.appendChild(li);
  }
}

function statusLabel(state: StudentState): string {
  switch (state) {
    case "working":
      return "Mengerjakan";
    case "submitted":
      return "Sudah Selesai";
    case "exit_requested":
      return "Minta Izin Keluar";
    case "violation":
      return "Pelanggaran";
    case "exited_approved":
      return "Keluar Disetujui";
    case "exited_offline_pin":
      return "Keluar PIN Offline";
    case "disconnected":
      return "Terputus";
  }
}

function statusClass(state: StudentState): string {
  switch (state) {
    case "working":
      return "st-working";
    case "submitted":
      return "st-submitted";
    case "exit_requested":
      return "st-exit-req";
    case "violation":
      return "st-violation";
    default:
      return "st-done";
  }
}

// ---------------------------------------------------------------------------
// Projector Modal, Popover & Sidebar Controls
// ---------------------------------------------------------------------------

function renderProjectorContent(active: ActiveSessionInfo, mode: "session" | "exit"): void {
  if (mode === "session") {
    projectorTitle.textContent = `QR Sesi Ujian: ${active.title}`;
    projectorSubtitle.textContent =
      "Minta siswa membuka eXambat di HP dan memindai kode QR ini.";
    projectorQrPlate.innerHTML = active.sessionQrSvg;
    projectorSid.textContent = active.sid;
    projectorPinBlock.hidden = true;
    projectorWs.textContent = active.wsUrl;
    projectorInstruction.textContent =
      "Setelah memindai QR, siswa mengisi Nama Lengkap dan Nomor Absen lalu otomatis masuk ke lembar soal terkunci.";
    btnProjSessionMode.className = "btn btn-primary btn-compact";
    btnProjExitMode.className = "btn btn-secondary btn-compact";
  } else {
    projectorTitle.textContent = `QR dan PIN Keluar Offline: ${active.title}`;
    projectorSubtitle.textContent =
      "Tampilkan hanya saat waktu selesai atau untuk siswa yang koneksi LAN-nya putus.";
    projectorQrPlate.innerHTML = active.exitQrSvg;
    projectorSid.textContent = active.sid;
    projectorPinBlock.hidden = false;
    projectorPin.textContent = active.exitPin;
    projectorWs.textContent = active.wsUrl;
    projectorInstruction.textContent =
      "Siswa dapat memindai QR Keluar ini atau mengetik PIN di atas pada menu Keluar Offline di aplikasi HP mereka.";
    btnProjSessionMode.className = "btn btn-secondary btn-compact";
    btnProjExitMode.className = "btn btn-accent btn-compact";
  }
}

function openProjectorModal(mode: "session" | "exit", trigger: HTMLElement): void {
  if (!snapshot.active) return;
  setBrowserMenuOpen(false);
  projectorTriggerEl = trigger;
  projectorMode = mode;
  renderProjectorContent(snapshot.active, mode);
  projectorModal.hidden = false;
  void syncViewportLayout();
  btnCloseProjector.focus();
}

function closeProjectorModal(): void {
  projectorMode = null;
  projectorModal.hidden = true;
  void syncViewportLayout();
  projectorTriggerEl?.focus();
  projectorTriggerEl = null;
}

function selectSidebarTab(tab: "session" | "roster"): void {
  const isSession = tab === "session";
  tabBtnSession.classList.toggle("active", isSession);
  tabBtnSession.setAttribute("aria-selected", String(isSession));
  tabBtnRoster.classList.toggle("active", !isSession);
  tabBtnRoster.setAttribute("aria-selected", String(!isSession));
  panelSession.hidden = !isSession;
  panelRoster.hidden = isSession;
}

function setSiteInfoOpen(next: boolean): void {
  siteInfoOpen = next;
  siteInfoBar.hidden = !siteInfoOpen;
  btnSiteInfo.setAttribute("aria-expanded", String(siteInfoOpen));
  void syncViewportLayout();
}

function applyBrowserMenuButtonState(open: boolean): void {
  if (!open && browserMenuOpen) {
    lastMenuClosedAtMs = performance.now();
  }
  browserMenuOpen = open;
  if (!IS_MENU_SURFACE) {
    browserMenuPopover.hidden = true;
    btnBrowserMenu.setAttribute("aria-expanded", String(open));
    btnBrowserMenu.classList.toggle("is-open", open);
  }
}

function setBrowserMenuOpen(next: boolean): void {
  if (!next) {
    applyBrowserMenuButtonState(false);
    void invoke("set_browser_menu_open", { open: false });
    return;
  }
  const rect = btnBrowserMenu.getBoundingClientRect();
  const anchorRight = Math.max(6, Math.round(window.innerWidth - rect.right));
  const anchorTop = Math.max(38, Math.round(rect.bottom + 4));
  void invoke<boolean>("set_browser_menu_open", {
    open: true,
    anchorRight,
    anchorTop,
  }).then((opened) => {
    applyBrowserMenuButtonState(opened);
  });
}

function selectSettingsSection(sec: string): void {
  document.querySelectorAll<HTMLButtonElement>("[data-settings-section]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.settingsSection === sec);
  });
  $("setSecAppearance").hidden = sec !== "appearance";
  $("setSecPrivacy").hidden = sec !== "privacy";
  $("setSecBrowser").hidden = sec !== "browser";
  $("setSecProctor").hidden = sec !== "proctor";
}

async function toggleActiveTabBookmark(): Promise<void> {
  const activeTab = tabs.find((t) => t.active);
  if (!activeTab || activeTab.isInternal) return;
  const [, nextList] = await invoke<[boolean, BookmarkItem[]]>("toggle_bookmark", {
    title: activeTab.title,
    url: activeTab.url,
  });
  prefs.bookmarks = nextList;
  renderBookmarks();
  updateBookmarkStarUI(activeTab);
}

async function stepZoom(delta: number | "reset"): Promise<void> {
  const activeTab = tabs.find((t) => t.active);
  const cur = activeTab?.zoom ?? prefs.settings.defaultZoom;
  const next = delta === "reset" ? 1.0 : Math.min(1.75, Math.max(0.75, cur + delta));
  await invoke("set_tab_zoom", { zoom: next });
}

// ---------------------------------------------------------------------------
// Event Wiring
// ---------------------------------------------------------------------------

function applyWinMaxIcon(isMax: boolean): void {
  iconWinMax.toggleAttribute("hidden", isMax);
  iconWinRestore.toggleAttribute("hidden", !isMax);
  btnWinMaximize.setAttribute("aria-label", isMax ? "Restore" : "Maximize");
}

btnToggleLeftRail.addEventListener("click", () => {
  void saveSettingsPatch({ leftRailCompact: !prefs.settings.leftRailCompact });
});

topNavToolbar.addEventListener("mousedown", (e) => {
  if (IS_MENU_SURFACE || e.button !== 0) return;
  const target = e.target as HTMLElement | null;
  if (target?.closest("button, input, select, a, form")) return;
  if (e.detail === 2) {
    void invoke<boolean>("win_toggle_maximize").then(applyWinMaxIcon);
  } else {
    void invoke("win_start_dragging");
  }
});

btnWinMinimize.addEventListener("click", () => void invoke("win_minimize"));
btnWinMaximize.addEventListener("click", () => {
  void invoke<boolean>("win_toggle_maximize").then(applyWinMaxIcon);
});
btnWinClose.addEventListener("click", () => void invoke("win_close"));

btnNewTab.addEventListener("click", () => {
  void invoke("create_tab", { url: "cbt://home", activate: true });
});

btnBack.addEventListener("click", () => void invoke("go_back"));
btnForward.addEventListener("click", () => void invoke("go_forward"));
btnReload.addEventListener("click", () => void invoke("reload_tab"));
btnHome.addEventListener("click", () => void invoke("navigate_tab", { input: "cbt://home" }));

btnSiteInfo.addEventListener("click", () => {
  setSiteInfoOpen(!siteInfoOpen);
});

btnCloseSiteInfo.addEventListener("click", () => {
  setSiteInfoOpen(false);
});

btnCopySiteUrl.addEventListener("click", () => {
  const activeTab = tabs.find((t) => t.active);
  if (activeTab && !activeTab.isInternal) {
    void navigator.clipboard.writeText(activeTab.url);
    btnCopySiteUrl.textContent = "Tersalin";
    setTimeout(() => {
      btnCopySiteUrl.textContent = "Salin URL";
    }, 1500);
  }
});

btnBookmarkStar.addEventListener("click", () => {
  void toggleActiveTabBookmark();
});

omniboxForm.addEventListener("submit", (e) => {
  e.preventDefault();
  const val = omniboxInput.value.trim();
  if (!val) return;
  void invoke("navigate_tab", { input: val });
  omniboxInput.blur();
});

btnUseCurrentUrl.addEventListener("click", () => {
  const activeTab = tabs.find((t) => t.active);
  if (!activeTab || activeTab.isInternal) return;
  fillExamFormFromPage(activeTab.title, activeTab.url);
  btnUseCurrentUrl.classList.add("is-accent-flash");
  setTimeout(() => btnUseCurrentUrl.classList.remove("is-accent-flash"), 550);
});

document.querySelectorAll<HTMLButtonElement>("[data-open-url]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const url = btn.dataset.openUrl;
    if (url) void invoke("navigate_tab", { input: url });
  });
});

btnToggleSidebar.addEventListener("click", () => {
  sidebarVisible = !sidebarVisible;
  proctorSidebar.classList.toggle("collapsed", !sidebarVisible);
  btnToggleSidebar.setAttribute("aria-expanded", String(sidebarVisible));
  btnToggleSidebar.classList.toggle("is-active", sidebarVisible);
  void syncViewportLayout();
});

// 3-Dot Browser Menu Wiring
btnBrowserMenu.addEventListener("pointerdown", () => {
  suppressNextMenuOpen =
    browserMenuOpen || performance.now() - lastMenuClosedAtMs < 200;
});

btnBrowserMenu.addEventListener("click", (e) => {
  e.stopPropagation();
  if (suppressNextMenuOpen || browserMenuOpen) {
    suppressNextMenuOpen = false;
    setBrowserMenuOpen(false);
    return;
  }
  setBrowserMenuOpen(true);
});

document.addEventListener("pointerdown", (e) => {
  if (IS_MENU_SURFACE || !browserMenuOpen) return;
  const target = e.target as Node | null;
  if (target && btnBrowserMenu.contains(target)) {
    return;
  }
  setBrowserMenuOpen(false);
});

menuNewTab.addEventListener("click", () => {
  setBrowserMenuOpen(false);
  void invoke("create_tab", { url: "cbt://home", activate: true });
});

menuOpenHistory.addEventListener("click", () => {
  setBrowserMenuOpen(false);
  void invoke("create_tab", { url: "cbt://history", activate: true });
});

menuToggleBookmarksBar.addEventListener("click", () => {
  setBrowserMenuOpen(false);
  void saveSettingsPatch({ showBookmarksBar: !prefs.settings.showBookmarksBar });
});

menuOpenDownloads.addEventListener("click", () => {
  setBrowserMenuOpen(false);
  void invoke("open_downloads_folder");
});

btnMenuZoomOut.addEventListener("click", () => void stepZoom(-0.1));
btnMenuZoomIn.addEventListener("click", () => void stepZoom(0.1));
btnMenuZoomReset.addEventListener("click", () => void stepZoom("reset"));

menuClearSiteCache.addEventListener("click", async () => {
  setBrowserMenuOpen(false);
  try {
    await invoke<string>("clear_site_cache", { reloadActive: true });
  } catch (err) {
    if (!IS_MENU_SURFACE) showSessionError(String(err));
  }
});

menuOpenSettings.addEventListener("click", () => {
  setBrowserMenuOpen(false);
  void invoke("create_tab", { url: "cbt://settings", activate: true });
});

// Settings & History Page Wiring
document.querySelectorAll<HTMLButtonElement>("[data-settings-section]").forEach((btn) => {
  btn.addEventListener("click", () => {
    if (btn.dataset.settingsSection) selectSettingsSection(btn.dataset.settingsSection);
  });
});

document.querySelectorAll<HTMLButtonElement>("[data-set-theme]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const mode = btn.dataset.setTheme as BrowserSettings["themeMode"] | undefined;
    if (mode) {
      void saveSettingsPatch({ themeMode: mode });
    }
  });
});

setCheckForceDarkWeb.addEventListener("change", () => {
  void saveSettingsPatch({ forceDarkWeb: setCheckForceDarkWeb.checked });
});

setSelectDefaultZoom.addEventListener("change", () => {
  const val = parseFloat(setSelectDefaultZoom.value);
  if (!Number.isNaN(val)) void saveSettingsPatch({ defaultZoom: val });
});

setCheckBookmarksBar.addEventListener("change", () => {
  void saveSettingsPatch({ showBookmarksBar: setCheckBookmarksBar.checked });
});

setSelectSearchEngine.addEventListener("change", () => {
  const val = setSelectSearchEngine.value as BrowserSettings["searchEngine"];
  void saveSettingsPatch({ searchEngine: val });
});

setSelectPinDigits.addEventListener("change", () => {
  const val = parseInt(setSelectPinDigits.value, 10);
  if (!Number.isNaN(val)) void saveSettingsPatch({ defaultPinDigits: val });
});

setCheckSoundAlerts.addEventListener("change", () => {
  void saveSettingsPatch({ soundAlerts: setCheckSoundAlerts.checked });
});

btnSetClearSiteCache.addEventListener("click", async () => {
  btnSetClearSiteCache.disabled = true;
  try {
    const msg = await invoke<string>("clear_site_cache", { reloadActive: true });
    showSettingsNotice(msg);
  } finally {
    btnSetClearSiteCache.disabled = false;
  }
});

btnSetClearAllData.addEventListener("click", async () => {
  if (!confirmWipeArmed) {
    confirmWipeArmed = true;
    btnSetClearAllData.textContent = "Klik Sekali Lagi untuk Konfirmasi";
    setTimeout(() => {
      confirmWipeArmed = false;
      btnSetClearAllData.textContent = "Hapus Data & Logout";
    }, 4000);
    return;
  }
  confirmWipeArmed = false;
  btnSetClearAllData.disabled = true;
  btnSetClearAllData.textContent = "Menghapus...";
  try {
    const msg = await invoke<string>("clear_all_browsing_data");
    showSettingsNotice(msg);
  } finally {
    btnSetClearAllData.disabled = false;
    btnSetClearAllData.textContent = "Hapus Data & Logout";
  }
});

btnSetOpenDownloads.addEventListener("click", () => {
  void invoke("open_downloads_folder");
});

formAddBookmark.addEventListener("submit", async (e) => {
  e.preventDefault();
  const title = inputBmTitle.value.trim();
  const url = inputBmUrl.value.trim();
  if (!title || !url) return;
  const normalized = url.startsWith("http://") || url.startsWith("https://") ? url : `https://${url}`;
  const [, nextList] = await invoke<[boolean, BookmarkItem[]]>("toggle_bookmark", {
    title,
    url: normalized,
  });
  prefs.bookmarks = nextList;
  inputBmTitle.value = "";
  inputBmUrl.value = "";
  renderBookmarks();
  updateBookmarkStarUI(tabs.find((t) => t.active));
  showSettingsNotice(`Bookmark "${title}" berhasil disimpan.`);
});

inputHistorySearch.addEventListener("input", () => {
  renderHistory();
});

btnClearAllHistory.addEventListener("click", async () => {
  prefs.history = await invoke<HistoryEntry[]>("clear_history");
  renderHistory();
});

// Proctor Sidebar Wiring
tabBtnSession.addEventListener("click", () => selectSidebarTab("session"));
tabBtnRoster.addEventListener("click", () => selectSidebarTab("roster"));

btnToggleSound.addEventListener("click", () => {
  void saveSettingsPatch({ soundAlerts: !prefs.settings.soundAlerts });
});

btnDismissAlert.addEventListener("click", () => {
  liveAlertBanner.hidden = true;
});

btnRefreshIps.addEventListener("click", () => void refreshLanIps());

sessionForm.addEventListener("submit", async (e) => {
  e.preventDefault();
  showSessionError(null);

  const examUrl = inputExamUrl.value.trim();
  const hostIp = selectHostIp.value.trim();
  const title = inputTitle.value.trim() || "Tugas eXambat";
  const customPin = inputCustomPin.value.trim();

  if (!examUrl) {
    showSessionError("Tautan Google Form atau web ujian wajib diisi.");
    inputExamUrl.focus();
    return;
  }

  const startLabel = btnStartSession.querySelector("span");
  btnStartSession.disabled = true;
  if (startLabel) startLabel.textContent = "Membuat Sesi...";
  try {
    snapshot = await invoke<SessionSnapshot>("start_exam_session", {
      title,
      examUrl,
      hostIp,
      customPin: customPin.length > 0 ? customPin : null,
    });
    pinVisible = false;
    renderSessionAndRoster();
  } catch (err) {
    showSessionError(String(err));
  } finally {
    btnStartSession.disabled = false;
    if (startLabel) startLabel.textContent = "Mulai Sesi dan Buat QR";
  }
});

selectActiveHostIp.addEventListener("change", async () => {
  const nextIp = selectActiveHostIp.value;
  if (!nextIp) return;
  try {
    snapshot = await invoke<SessionSnapshot>("update_session_host_ip", { hostIp: nextIp });
    renderSessionAndRoster();
  } catch (err) {
    showSessionError(String(err));
  }
});

btnTogglePin.addEventListener("click", () => {
  pinVisible = !pinVisible;
  renderSessionAndRoster();
});

btnOpenProjectorSession.addEventListener("click", () => {
  openProjectorModal("session", btnOpenProjectorSession);
});

btnOpenProjectorExit.addEventListener("click", () => {
  openProjectorModal("exit", btnOpenProjectorExit);
});

btnProjSessionMode.addEventListener("click", () => {
  if (snapshot.active) {
    projectorMode = "session";
    renderProjectorContent(snapshot.active, "session");
  }
});

btnProjExitMode.addEventListener("click", () => {
  if (snapshot.active) {
    projectorMode = "exit";
    renderProjectorContent(snapshot.active, "exit");
  }
});

btnCloseProjector.addEventListener("click", closeProjectorModal);

projectorModal.addEventListener("click", (e) => {
  if (e.target === projectorModal) closeProjectorModal();
});

btnStopSession.addEventListener("click", async () => {
  snapshot = await invoke<SessionSnapshot>("stop_exam_session");
  renderSessionAndRoster();
});

btnApproveAll.addEventListener("click", async () => {
  snapshot = await invoke<SessionSnapshot>("approve_all_exits");
  renderSessionAndRoster();
  rosterFeedback.textContent = "Perintah izin keluar dikirim ke seluruh siswa terhubung.";
  rosterFeedback.hidden = false;
  setTimeout(() => {
    rosterFeedback.hidden = true;
  }, 4000);
});

btnExportCsv.addEventListener("click", async () => {
  try {
    const savedPath = await invoke<string>("export_session_csv");
    if (savedPath) {
      rosterFeedback.textContent = `Rekap CSV disimpan: ${savedPath}`;
      rosterFeedback.hidden = false;
    }
  } catch (err) {
    rosterFeedback.textContent = `Gagal mengekspor CSV: ${String(err)}`;
    rosterFeedback.hidden = false;
  }
});

// Chrome Keyboard Shortcuts
window.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    if (projectorMode !== null) {
      e.preventDefault();
      closeProjectorModal();
      return;
    }
    if (IS_MENU_SURFACE || browserMenuOpen) {
      e.preventDefault();
      setBrowserMenuOpen(false);
      if (!IS_MENU_SURFACE) btnBrowserMenu.focus();
      return;
    }
    if (siteInfoOpen) {
      e.preventDefault();
      setSiteInfoOpen(false);
      return;
    }
  }

  const key = e.key.toLowerCase();
  if (e.ctrlKey && e.shiftKey && key === "b") {
    e.preventDefault();
    void saveSettingsPatch({ showBookmarksBar: !prefs.settings.showBookmarksBar });
  } else if (e.ctrlKey && !e.shiftKey && key === "d") {
    e.preventDefault();
    void toggleActiveTabBookmark();
  } else if (e.ctrlKey && !e.shiftKey && key === "h") {
    e.preventDefault();
    void invoke("create_tab", { url: "cbt://history", activate: true });
  } else if (e.ctrlKey && !e.shiftKey && key === "l") {
    e.preventDefault();
    omniboxInput.focus();
    omniboxInput.select();
  } else if (e.ctrlKey && !e.shiftKey && key === "t") {
    e.preventDefault();
    void invoke("create_tab", { url: "cbt://home", activate: true });
  } else if (e.ctrlKey && !e.shiftKey && key === "w") {
    const activeTab = tabs.find((t) => t.active);
    if (activeTab) {
      e.preventDefault();
      void invoke("close_tab", { tabId: activeTab.id });
    }
  } else if (e.ctrlKey && key === "r") {
    e.preventDefault();
    if (e.shiftKey) {
      void invoke("clear_site_cache", { reloadActive: true });
    } else {
      void invoke("reload_tab");
    }
  } else if (e.ctrlKey && (e.key === "+" || e.key === "=")) {
    e.preventDefault();
    void stepZoom(0.1);
  } else if (e.ctrlKey && e.key === "-") {
    e.preventDefault();
    void stepZoom(-0.1);
  } else if (e.ctrlKey && e.key === "0") {
    e.preventDefault();
    void stepZoom("reset");
  }
});

// ---------------------------------------------------------------------------
// Bootstrap
// ---------------------------------------------------------------------------

async function init(): Promise<void> {
  if (IS_MENU_SURFACE) {
    browserMenuPopover.hidden = false;
    const reportHeight = (): void => {
      const h = Math.ceil(browserMenuPopover.getBoundingClientRect().height);
      if (h > 100) {
        void invoke("set_menu_content_height", { height: h });
      }
    };
    const ro = new ResizeObserver(reportHeight);
    ro.observe(browserMenuPopover);

    await listen<TabInfo[]>("tabs-updated", (event) => {
      tabs = event.payload;
      const activeTab = tabs.find((t) => t.active);
      const zoomPct = Math.round(((activeTab?.zoom ?? prefs.settings.defaultZoom) || 1) * 100);
      menuZoomReadout.textContent = `${zoomPct}%`;
    });

    await listen<PrefsSnapshot>("prefs-updated", (event) => {
      prefs = event.payload;
      renderPrefsState();
    });

    await listen<string>("effective-theme-changed", (event) => {
      prefs.effectiveTheme = event.payload;
      applyEffectiveTheme(prefs.effectiveTheme);
    });

    prefs = await invoke<PrefsSnapshot>("get_prefs_snapshot");
    tabs = await invoke<TabInfo[]>("list_tabs");
    renderPrefsState();
    const activeTab = tabs.find((t) => t.active);
    const zoomPct = Math.round(((activeTab?.zoom ?? prefs.settings.defaultZoom) || 1) * 100);
    menuZoomReadout.textContent = `${zoomPct}%`;
    requestAnimationFrame(reportHeight);
    return;
  }

  browserMenuPopover.hidden = true;

  await listen<boolean>("browser-menu-state", (event) => {
    applyBrowserMenuButtonState(event.payload);
  });

  await listen<boolean>("window-maximized", (event) => {
    applyWinMaxIcon(event.payload);
  });

  await listen<PrefsSnapshot>("prefs-updated", (event) => {
    prefs = event.payload;
    renderPrefsState();
    void syncViewportLayout();
  });

  await listen<BookmarkItem[]>("bookmarks-updated", (event) => {
    prefs.bookmarks = event.payload;
    renderBookmarks();
    updateBookmarkStarUI(tabs.find((t) => t.active));
  });

  await listen<string>("settings-notice", (event) => {
    showSettingsNotice(event.payload);
  });

  await listen<TabInfo[]>("tabs-updated", (event) => {
    tabs = event.payload;
    renderTabs();
  });

  await listen<HistoryEntry[]>("history-updated", (event) => {
    prefs.history = event.payload;
    renderHistory();
  });

  await listen<string>("effective-theme-changed", (event) => {
    prefs.effectiveTheme = event.payload;
    applyEffectiveTheme(prefs.effectiveTheme);
  });

  await listen<SessionSnapshot>("session-updated", (event) => {
    snapshot = event.payload;
    renderSessionAndRoster();
  });

  await listen<ProctorAlert>("student-alert", (event) => {
    const alert = event.payload;
    liveAlertText.textContent = alert.message;
    liveAlertBanner.classList.toggle("is-request", alert.kind === "exit_request");
    liveAlertBanner.hidden = false;
    playTeacherChime(alert.kind);
  });

  await listen<string>("proctor-error", (event) => {
    showSessionError(event.payload);
  });

  prefs = await invoke<PrefsSnapshot>("get_prefs_snapshot");
  renderPrefsState();
  await refreshLanIps();
  tabs = await invoke<TabInfo[]>("list_tabs");
  snapshot = await invoke<SessionSnapshot>("get_session_snapshot");
  renderTabs();
  renderSessionAndRoster();
  applyWinMaxIcon(await invoke<boolean>("win_is_maximized"));
  await syncViewportLayout();
}

void init();
