"use strict";

/* ---------- i18n ---------- */
const I18N = {
  en: {
    tagline: "Docker Manager", live: "Live", cpu: "CPU", memory: "Memory", gpu: "GPU", network: "Network",
    temperatures: "Temperatures", system: "System", disks: "Disks",
    containers: "Containers", files: "Files", topProcesses: "Top processes",
    topHint: "by CPU, refreshed every second", name: "Name", image: "Image",
    state: "State", ports: "Ports", actions: "Actions", memoryLabel: "Memory",
    cores: "Cores", load: "Load", used: "Used", total: "Total",
    available: "Available", cached: "Cached", util: "Util", mem: "Mem",
    power: "Power", fan: "Fan", hostname: "Hostname", uptime: "Uptime",
    cpuMemHistory: "CPU & Memory — history", gpuHistory: "GPU — history",
    netHistory: "Network — history", up: "↑ Up", go: "Go",
    filesHint: "read-only browser", type: "Type", size: "Size", modified: "Modified",
    dir: "Directory", file: "File", start: "Start", stop: "Stop", restart: "Restart",
    footerTag: "— Docker manager, real-time from /proc, /sys and Docker API",
    noData: "No data", noGpu: "No GPU detected", noTemps: "No temperature sensors",
    noDisks: "No disks", noNet: "No interfaces", noContainers: "No containers",
    lastUpdate: "Updated", disconnected: "Disconnected", reconnecting: "Reconnecting…",
    io: "I/O", rx: "↓", tx: "↑", swap: "Swap", free: "Free",
    minMax: "Min / Max", temp: "Temp",
    powerOnHours: "Power-on hours", hours: "h", powerCycles: "Power cycles",
    wearRemaining: "Wear remaining", written: "Written", readTotal: "Read",
    badSectors: "Bad sectors", uncorrectable: "Uncorrectable errors",
    loginTitle: "Dora — sign in", loginHint: "Enter the access token set with DORA_TOKEN.",
    loginBtn: "Sign in", logout: "Logout", loginError: "Invalid token",
    dashboard: "Dashboard", images: "Images", volumes: "Volumes", networks: "Networks", stacks: "Stacks",
    create: "Create", pull: "Pull", refresh: "Refresh", inspect: "Inspect", logs: "Logs", exec: "Exec",
    containerDetail: "Container detail", deploy: "Deploy", deployStack: "Deploy stack",
    created: "Created", remove: "Remove", noImages: "No images", noVolumes: "No volumes",
    noNetworks: "No networks", noStacks: "No stacks detected", rename: "Rename", prune: "Prune",
    pruneConfirm: "Prune unused items? This cannot be undone.", renamed: "Renamed", pruned: "Pruned",
    inspectFailed: "Inspect failed", top: "Top", stats: "Stats", duplicate: "Duplicate", update: "Update",
    history: "History", push: "Push", tag: "Tag", search: "Search", connect: "Connect", build: "Build",
    events: "Events", systemTab: "System", time: "Time", type: "Type", action: "Action",
    containersPrune: "Containers — prune", noEvents: "No events", diskUsage: "Disk usage",
    backupNote: "A backup snapshot is taken automatically before this action.",
    confirmTitle: "Are you sure?", cancel: "Cancel", confirm: "Confirm",
    backupTaken: "Backup taken", backupFailed: "Backup failed — action cancelled",
    validate: "Validate", redeploy: "Redeploy (stop + remove existing)", edit: "Edit",
    validOk: "Valid", validErrors: "Invalid", yamlHint: "YAML must have services with image, ports, environment, volumes, networks.",
    filter: "Filter…", all: "All", running: "running", exited: "exited", paused: "paused",
    restarting: "restarting", dead: "dead", tagged: "tagged", untagged: "untagged",
    directories: "Directories", filesOnly: "Files", sortCpu: "CPU ↓", sortMem: "Memory ↓",
    sortName: "Name A–Z", noResults: "No results", showing: "Showing", of: "of", results: "results",
  },
  ro: {
    tagline: "Manager de Docker", live: "Live", cpu: "CPU", memory: "Memorie", gpu: "GPU", network: "Rețea",
    temperatures: "Temperaturi", system: "Sistem", disks: "Discuri",
    containers: "Containere", files: "Fișiere", topProcesses: "Procese de top",
    topHint: "după CPU, actualizat în fiecare secundă", name: "Nume", image: "Imagine",
    state: "Stare", ports: "Porturi", actions: "Acțiuni", memoryLabel: "Memorie",
    cores: "Nuclee", load: "Load", used: "Utilizat", total: "Total",
    available: "Disponibil", cached: "Cache", util: "Utilizare", mem: "Mem",
    power: "Putere", fan: "Ventilator", hostname: "Hostname", uptime: "Uptime",
    cpuMemHistory: "CPU & Memorie — istoric", gpuHistory: "GPU — istoric",
    netHistory: "Rețea — istoric", up: "↑ Sus", go: "Mergi",
    filesHint: "browser doar-lectură", type: "Tip", size: "Mărime", modified: "Modificat",
    dir: "Director", file: "Fișier", start: "Pornire", stop: "Oprire", restart: "Repornire",
    footerTag: "— manager de Docker, date în timp real din /proc, /sys și Docker API",
    noData: "Fără date", noGpu: "Nicio placă video detectată", noTemps: "Fără senzori de temperatură",
    noDisks: "Fără discuri", noNet: "Fără interfețe", noContainers: "Fără containere",
    lastUpdate: "Actualizat", disconnected: "Deconectat", reconnecting: "Reconectare…",
    io: "I/O", rx: "↓", tx: "↑", swap: "Swap", free: "Liber",
    minMax: "Min / Max", temp: "Temp",
    powerOnHours: "Ore de funcționare", hours: "h", powerCycles: "Cicluri de pornire",
    wearRemaining: "Uzură rămasă", written: "Scris", readTotal: "Citit",
    badSectors: "Sectoare defecte", uncorrectable: "Erori necorectabile",
    loginTitle: "Dora — autentificare", loginHint: "Introduceți tokenul setat cu DORA_TOKEN.",
    loginBtn: "Autentificare", logout: "Logout", loginError: "Token invalid",
    dashboard: "Dashboard", images: "Imagini", volumes: "Volume", networks: "Rețele", stacks: "Stacks",
    create: "Creare", pull: "Pull", refresh: "Refresh", inspect: "Inspect", logs: "Logs", exec: "Exec",
    containerDetail: "Detalii container", deploy: "Deploy", deployStack: "Deploy stack",
    created: "Creat", remove: "Șterge", noImages: "Fără imagini", noVolumes: "Fără volume",
    noNetworks: "Fără rețele", noStacks: "Fără stacks detectate", rename: "Rename", prune: "Prune",
    pruneConfirm: "Prune elemente neutilizate? Acțiunea nu poate fi anulată.", renamed: "Renamed", pruned: "Pruned",
    inspectFailed: "Inspect eșuat", top: "Top", stats: "Stats", duplicate: "Duplicate", update: "Update",
    history: "History", push: "Push", tag: "Tag", search: "Search", connect: "Connect", build: "Build",
    events: "Events", systemTab: "System", time: "Time", type: "Type", action: "Action",
    containersPrune: "Containere — prune", noEvents: "Fără evenimente", diskUsage: "Utilizare disc",
    backupNote: "Un backup este făcut automat înainte de acțiune.",
    confirmTitle: "Sigur?", cancel: "Anulează", confirm: "Confirmă",
    backupTaken: "Backup făcut", backupFailed: "Backup eșuat — acțiune anulată",
    validate: "Validează", redeploy: "Redeploy (stop + remove existent)", edit: "Editează",
    validOk: "Valid", validErrors: "Invalid", yamlHint: "YAML trebuie să aibă services cu image, ports, environment, volumes, networks.",
    filter: "Filtrează…", all: "Toate", running: "running", exited: "exited", paused: "paused",
    restarting: "restarting", dead: "dead", tagged: "cu tag", untagged: "fără tag",
    directories: "Directoare", filesOnly: "Fișiere", sortCpu: "CPU ↓", sortMem: "Memorie ↓",
    sortName: "Nume A–Z", noResults: "Fără rezultate", showing: "Afișate", of: "din", results: "rezultate",
  },
};
let lang = localStorage.getItem("dora-lang") || "en";
const $ = (id) => document.getElementById(id);
function t(key) { return (I18N[lang] && I18N[lang][key]) || I18N.en[key] || key; }
function applyI18n() {
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (t(key)) el.textContent = t(key);
  });
  document.querySelectorAll("[data-i18n-ph]").forEach((el) => {
    const key = el.getAttribute("data-i18n-ph");
    if (t(key)) el.placeholder = t(key);
  });
  document.documentElement.lang = lang;
}
function setLang(l) {
  lang = l;
  localStorage.setItem("dora-lang", lang);
  const en = $("langEn"), ro = $("langRo");
  if (en) en.setAttribute("aria-pressed", String(lang === "en"));
  if (ro) ro.setAttribute("aria-pressed", String(lang === "ro"));
  applyI18n();
  renderAll(lastSnapshot);
}
$("langEn")?.addEventListener("click", () => setLang("en"));
$("langRo")?.addEventListener("click", () => setLang("ro"));
(function syncLangBtns() {
  const en = $("langEn"), ro = $("langRo");
  if (en) en.setAttribute("aria-pressed", String(lang === "en"));
  if (ro) ro.setAttribute("aria-pressed", String(lang === "ro"));
})();

/* ---------- helpers ---------- */
function fmtBytes(n) {
  if (n == null || isNaN(n)) return "—";
  const u = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
  let i = 0, v = Number(n);
  while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
  return (i === 0 ? v.toFixed(0) : v.toFixed(1)) + " " + u[i];
}
function fmtRate(bps) {
  if (bps == null || isNaN(bps)) return "—";
  const u = ["B/s", "KiB/s", "MiB/s", "GiB/s"];
  let i = 0, v = Number(bps);
  while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
  return (i === 0 ? v.toFixed(0) : v.toFixed(1)) + " " + u[i];
}
function fmtPct(v) { return v == null || isNaN(v) ? "—" : v.toFixed(1) + "%"; }
function fmtTemp(v) { return v == null || isNaN(v) ? "—" : v.toFixed(1) + "°C"; }
function fmtUptime(s) {
  if (!s && s !== 0) return "—";
  const d = Math.floor(s / 86400), h = Math.floor((s % 86400) / 3600),
        m = Math.floor((s % 3600) / 60), sec = s % 60;
  return (d ? d + "d " : "") + String(h).padStart(2, "0") + ":" +
         String(m).padStart(2, "0") + ":" + String(sec).padStart(2, "0");
}
function fmtDate(ts) {
  if (!ts) return "—";
  return new Date(ts * 1000).toLocaleString();
}
function esc(s) {
  return String(s ?? "").replace(/[&<>"']/g, (c) =>
    ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}
const ICONS = {
  start: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M6 4l14 8-14 8z"/></svg>',
  stop: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="6" y="6" width="12" height="12" rx="2"/></svg>',
  restart: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12a9 9 0 1 1-3-6.7M21 3v5h-5"/></svg>',
  remove: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6"/></svg>',
  edit: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 20l1-4L16 5l3 3-11 11-4 1z"/></svg>',
  inspect: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><path d="M21 21l-4.3-4.3"/></svg>',
  logs: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 6h16M4 12h16M4 18h10"/></svg>',
  pause: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M8 5v14M16 5v14"/></svg>',
};
function iconBtn(act, id, label, extra) {
  return `<button class="icon-btn${extra ? " " + extra : ""}" data-act="${act}" data-id="${esc(id)}" title="${esc(label)}" aria-label="${esc(label)}">${ICONS[act] || ""}</button>`;
}
function portLink(p) {
  const m = String(p).match(/^(?:[^:]+:)?(\d+)->(\d+)\s*\(.*\)/) || String(p).match(/^(?:[^:]+:)?(\d+)->(\d+)/);
  if (m) {
    const host = window.location.hostname || "localhost";
    return `<a class="port-link" href="http://${esc(host)}:${m[1]}" target="_blank" rel="noopener noreferrer" title="${esc(p)}">${esc(p)}</a>`;
  }
  const exposed = String(p).match(/^(\d+)\s*\(.*exposed\)/);
  if (exposed) return `<span class="dim small" title="${esc(p)}">${esc(p)}</span>`;
  return `<span class="dim small">${esc(p)}</span>`;
}
function tempColor(c) {
  if (c >= 85) return "var(--danger)";
  if (c >= 70) return "var(--warn)";
  return "var(--accent-2)";
}
async function api(path, opts) {
  const r = await fetch(path, { credentials: "same-origin", ...(opts || {}) });
  if (!r.ok) throw new Error(r.status);
  return r;
}
let confirmResolve = null;
function showConfirm(title, text, safe) {
  return new Promise((resolve) => {
    confirmResolve = resolve;
    $("confirmTitle").textContent = title;
    $("confirmText").textContent = text;
    $("confirmSafeNote").style.display = safe ? "" : "none";
    $("confirmOverlay").classList.remove("hidden");
  });
}
function closeConfirm(result) {
  $("confirmOverlay").classList.add("hidden");
  if (confirmResolve) { confirmResolve(result); confirmResolve = null; }
}
$("confirmOk").addEventListener("click", () => closeConfirm(true));
$("confirmCancel").addEventListener("click", () => closeConfirm(false));
async function backupBefore(id, kind) {
  try {
    await api(`/api/containers/${encodeURIComponent(id)}/backup`, {
      method: "POST", headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ kind: kind || "inspect" }),
    });
    return true;
  } catch (e) { return false; }
}
async function safeConfirm(title, text, backupId) {
  const ok = await showConfirm(title, text, !!backupId);
  if (!ok) return false;
  if (backupId && !(await backupBefore(backupId, "inspect"))) {
    alert(t("backupFailed"));
    return false;
  }
  return true;
}

/* ---------- charts ---------- */
function setupCanvas(canvas) {
  const dpr = window.devicePixelRatio || 1;
  const w = canvas.clientWidth, h = canvas.clientHeight || parseInt(canvas.getAttribute("height"), 10) || 160;
  canvas.width = w * dpr; canvas.height = h * dpr;
  const ctx = canvas.getContext("2d");
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  return { ctx, w, h };
}
function drawAxes(ctx, w, h, pad, maxY, unit) {
  ctx.clearRect(0, 0, w, h);
  ctx.strokeStyle = "#232d38"; ctx.fillStyle = "#8b98a5";
  ctx.font = "11px system-ui, sans-serif"; ctx.lineWidth = 1;
  for (let i = 0; i <= 4; i++) {
    const y = pad.top + (h - pad.top - pad.bottom) * (i / 4);
    ctx.beginPath(); ctx.moveTo(pad.left, y); ctx.lineTo(w - pad.right, y); ctx.stroke();
    ctx.fillText(Math.round(maxY * (1 - i / 4)) + unit, 4, y + 4);
  }
}
function drawSeries(ctx, w, h, pad, series, maxY) {
  const x0 = pad.left, x1 = w - pad.right, y0 = pad.top, y1 = h - pad.bottom;
  series.forEach((s) => {
    if (!s.data || s.data.length < 2) return;
    ctx.strokeStyle = s.color; ctx.lineWidth = 2; ctx.beginPath();
    s.data.forEach((p, i) => {
      const x = x0 + (i / (s.data.length - 1)) * (x1 - x0);
      const y = y1 - ((p.value ?? 0) / maxY) * (y1 - y0);
      i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
    });
    ctx.stroke();
  });
}
function drawLegend(ctx, w, pad, items) {
  let x = pad.left + 8;
  ctx.font = "11px system-ui, sans-serif";
  items.forEach((it) => {
    ctx.fillStyle = it.color; ctx.fillRect(x, 6, 14, 3);
    ctx.fillStyle = "#8b98a5"; ctx.fillText(it.label, x + 18, 12);
    x += 18 + ctx.measureText(it.label).width + 16;
  });
}
function drawCpuMemChart(hist) {
  const c = $("chartCpuMem"); if (!c) return;
  const { ctx, w, h } = setupCanvas(c);
  const pad = { left: 42, right: 10, top: 18, bottom: 8 };
  drawAxes(ctx, w, h, pad, 100, "%");
  drawSeries(ctx, w, h, pad, [
    { color: "#2ea6ff", data: hist.map((p) => ({ value: p.cpu })) },
    { color: "#22c55e", data: hist.map((p) => ({ value: p.mem_pct })) },
  ], 100);
  drawLegend(ctx, w, pad, [
    { color: "#2ea6ff", label: "CPU %" },
    { color: "#22c55e", label: "MEM %" },
  ]);
}
function drawGpuChart(hist) {
  const c = $("chartGpu"); if (!c) return;
  const { ctx, w, h } = setupCanvas(c);
  const pad = { left: 42, right: 10, top: 18, bottom: 8 };
  drawAxes(ctx, w, h, pad, 100, "%");
  drawSeries(ctx, w, h, pad, [
    { color: "#f59e0b", data: hist.map((p) => ({ value: p.gpu_util ?? 0 })) },
    { color: "#a78bfa", data: hist.map((p) => ({ value: p.gpu_mem_pct ?? 0 })) },
  ], 100);
  const temps = hist.map((p) => ({ value: p.gpu_temp ?? 0 }));
  if (temps.length >= 2) {
    ctx.strokeStyle = "#ef4444"; ctx.setLineDash([5, 4]); ctx.lineWidth = 2; ctx.beginPath();
    temps.forEach((p, i) => {
      const x = pad.left + (i / (temps.length - 1)) * (w - pad.right - pad.left);
      const y = (h - pad.bottom) - (p.value / 100) * (h - pad.top - pad.bottom);
      i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
    });
    ctx.stroke(); ctx.setLineDash([]);
  }
  drawLegend(ctx, w, pad, [
    { color: "#f59e0b", label: "GPU util %" },
    { color: "#a78bfa", label: "GPU mem %" },
    { color: "#ef4444", label: "Temp °C" },
  ]);
}
function drawNetChart(hist) {
  const c = $("chartNet"); if (!c) return;
  const { ctx, w, h } = setupCanvas(c);
  const pad = { left: 52, right: 10, top: 18, bottom: 8 };
  const max = Math.max(1, ...hist.flatMap((p) => [p.rx_bps || 0, p.tx_bps || 0]));
  drawAxes(ctx, w, h, pad, max, "");
  drawSeries(ctx, w, h, pad, [
    { color: "#2ea6ff", data: hist.map((p) => ({ value: p.rx_bps || 0 })) },
    { color: "#f59e0b", data: hist.map((p) => ({ value: p.tx_bps || 0 })) },
  ], max);
  drawLegend(ctx, w, pad, [
    { color: "#2ea6ff", label: "RX" },
    { color: "#f59e0b", label: "TX" },
  ]);
}

/* ---------- filters ---------- */
function matchesQuery(q, ...fields) {
  const needle = (q || "").trim().toLowerCase();
  if (!needle) return true;
  return fields.some((f) => String(f ?? "").toLowerCase().includes(needle));
}
function setCount(id, shown, total) {
  const el = $(id);
  if (el) el.textContent = `${t("showing")} ${shown} ${t("of")} ${total} ${t("results")}`;
}
function fillSelect(id, values, keep) {
  const sel = $(id);
  if (!sel) return;
  const cur = keep ? sel.value : "all";
  sel.innerHTML = `<option value="all">${t("all")}</option>` +
    values.map((v) => `<option value="${esc(v)}">${esc(v)}</option>`).join("");
  if (values.includes(cur)) sel.value = cur;
}
function bindFilter(id, onChange) {
  const el = $(id);
  if (!el) return;
  el.addEventListener("input", onChange);
  el.addEventListener("change", onChange);
}
let lastSnapshot = null;
function setCardState(cardId, state) {
  const card = $(cardId);
  if (!card) return;
  card.dataset.state = state;
  const dot = card.querySelector(".card-status");
  if (dot) dot.className = "card-status" + (state === "ok" ? "" : " " + state);
}
function setBar(id, pct, valId, valText) {
  const bar = $(id);
  if (bar) bar.style.width = Math.min(100, Math.max(0, pct || 0)) + "%";
  if (valId) { const el = $(valId); if (el) el.textContent = valText; }
}
function renderAll(snap) {
  if (!snap) return;
  lastSnapshot = snap;
  const host = snap.host || {};
  const gpu = snap.gpu || null;
  const hist = snap.history || [];
  const set = (id, v) => { const el = $(id); if (el) el.textContent = v; };

  const cpu = host.cpu || {};
  $("cpuTotal").textContent = fmtPct(cpu.total);
  $("cpuModel").textContent = cpu.model || "—";
  $("cpuCores").textContent = cpu.cores ?? (cpu.per_core ? cpu.per_core.length : "—");
  $("loadAvg").textContent = host.load1 != null
    ? `${host.load1.toFixed(2)} / ${host.load5.toFixed(2)} / ${host.load15.toFixed(2)}` : "—";
  const coreBox = $("coreBars");
  coreBox.innerHTML = "";
  (cpu.per_core || []).forEach((v, i) => {
    const row = document.createElement("div");
    row.className = "core-row";
    const freq = cpu.freq_mhz && cpu.freq_mhz[i] != null ? ` · ${cpu.freq_mhz[i].toFixed(0)} MHz` : "";
    row.innerHTML = `<span class="lbl">CPU${i}${freq}</span>
      <span class="track"><div style="width:${Math.min(100, Math.max(0, v))}%"></div></span>
      <span class="val">${v.toFixed(1)}%</span>`;
    coreBox.appendChild(row);
  });

  const mem = host.mem || {};
  set("memPct", fmtPct(mem.percent));
  const memBar = $("memBar");
  if (memBar) memBar.style.width = Math.min(100, Math.max(0, mem.percent || 0)) + "%";
  set("memUsed", fmtBytes(mem.used));
  set("memTotal", fmtBytes(mem.total));
  set("memAvail", fmtBytes(mem.available));
  set("memCached", fmtBytes(mem.cached));
  set("swapInfo", mem.swap_total
    ? `${fmtBytes(mem.swap_used)} / ${fmtBytes(mem.swap_total)}` : "—");

  const gs = snap.gpu_stats || {};
  if (gpu) {
    set("gpuTemp", fmtTemp(gpu.temp_c));
    const gpuTempEl = $("gpuTemp");
    if (gpuTempEl) gpuTempEl.style.color = gpu.temp_c != null ? tempColor(gpu.temp_c) : "";
    set("gpuName", gpu.name || "—");
    set("gpuUtil", fmtPct(gpu.util_pct));
    set("gpuMem", gpu.mem_used_mib != null && gpu.mem_total_mib != null
      ? `${gpu.mem_used_mib.toFixed(0)} / ${gpu.mem_total_mib.toFixed(0)} MiB` : "—");
    set("gpuPower", gpu.power_w != null
      ? `${gpu.power_w.toFixed(1)}${gpu.power_limit_w != null ? " / " + gpu.power_limit_w.toFixed(0) : ""} W` : "—");
    set("gpuFan", gpu.fan_pct != null ? gpu.fan_pct.toFixed(0) + "%" : "—");
    set("gpuClockSm", gpu.clock_sm_mhz != null ? gpu.clock_sm_mhz.toFixed(0) + " MHz" : "—");
    set("gpuClockMem", gpu.clock_mem_mhz != null ? gpu.clock_mem_mhz.toFixed(0) + " MHz" : "—");
    set("gpuSource", gpu.source ? `Source: ${gpu.source}` : "");
    set("gpuTempRange", gs.temp_min != null && gs.temp_max != null
      ? `${gs.temp_min.toFixed(1)} / ${gs.temp_max.toFixed(1)}°C` : "—");
    set("gpuUtilRange", gs.util_min != null && gs.util_max != null
      ? `${gs.util_min.toFixed(1)} / ${gs.util_max.toFixed(1)}%` : "—");
  } else {
    set("gpuTemp", "—");
    set("gpuName", t("noGpu"));
    ["gpuUtil", "gpuMem", "gpuPower", "gpuFan", "gpuClockSm", "gpuClockMem"].forEach((id) => set(id, "—"));
    set("gpuSource", "");
    set("gpuTempRange", "—");
    set("gpuUtilRange", "—");
  }

  const netBox = $("netList");
  netBox.innerHTML = "";
  const nets = host.net || [];
  const netQ = $("netFilter")?.value || "";
  const shownNets = nets.filter((n) => matchesQuery(netQ, n.iface));
  setCount("netCount", shownNets.length, nets.length);
  if (!shownNets.length) netBox.innerHTML = `<p class="dim">${t("noResults")}</p>`;
  shownNets.forEach((n) => {
    const row = document.createElement("div");
    row.className = "net-row";
    row.innerHTML = `<span class="iface">${esc(n.iface)}</span>
      <span class="rates">${t("rx")} ${fmtRate(n.rx_bps)} &nbsp; ${t("tx")} ${fmtRate(n.tx_bps)}</span>
      <span class="dim small">${fmtBytes(n.rx_total)} ↓ / ${fmtBytes(n.tx_total)} ↑</span>`;
    netBox.appendChild(row);
  });
  $("netTotals").textContent = nets.length
    ? `${t("rx")} ${fmtRate(nets.reduce((a, n) => a + (n.rx_bps || 0), 0))} · ${t("tx")} ${fmtRate(nets.reduce((a, n) => a + (n.tx_bps || 0), 0))}`
    : "—";

  const tempBox = $("tempList");
  tempBox.innerHTML = "";
  const temps = host.temps || [];
  const tempQ = $("tempFilter")?.value || "";
  const shownTemps = temps.filter((tp) => matchesQuery(tempQ, tp.name));
  setCount("tempCount", shownTemps.length, temps.length);
  if (!shownTemps.length) tempBox.innerHTML = `<p class="dim">${t("noResults")}</p>`;
  shownTemps.forEach((tp) => {
    const row = document.createElement("div");
    row.className = "temp-row";
    row.innerHTML = `<span>${esc(tp.name)}</span>
      <span class="bar"><div class="fill" style="width:${Math.min(100, tp.temp_c)}%;background:${tempColor(tp.temp_c)}"></div></span>
      <b style="color:${tempColor(tp.temp_c)}">${fmtTemp(tp.temp_c)}</b>`;
    tempBox.appendChild(row);
  });

  $("sysHost").textContent = host.hostname || "—";
  $("hostLine").textContent = host.hostname
    ? `${host.hostname} · ${host.os || ""} · ${host.kernel || ""}` : "—";
  $("histRange").textContent = hist.length ? `${hist.length} samples` : "—";
  $("sysOs").textContent = host.os || "—";
  $("sysKernel").textContent = host.kernel || "—";
  $("sysUptime").textContent = fmtUptime(host.uptime_s);

  const diskBox = $("diskList");
  diskBox.innerHTML = "";
  const disks = host.disks || [];
  const diskQ = $("diskFilter")?.value || "";
  const shownDisks = disks.filter((d) => matchesQuery(diskQ, d.mount));
  setCount("diskCount", shownDisks.length, disks.length);
  if (!shownDisks.length) diskBox.innerHTML = `<p class="dim">${t("noResults")}</p>`;
  shownDisks.forEach((d) => {
    const row = document.createElement("div");
    row.className = "disk-row";
    let healthHtml = "";
    if (d.health) {
      const h = d.health;
      const bits = [];
      if (h.model) bits.push(esc(h.model));
      if (h.kind) bits.push(esc(h.kind));
      if (h.smart_status) bits.push(`SMART: ${esc(h.smart_status)}`);
      if (h.power_on_hours != null) bits.push(`${t("powerOnHours")}: ${h.power_on_hours.toLocaleString()} ${t("hours")}`);
      if (h.power_cycles != null) bits.push(`${t("powerCycles")}: ${h.power_cycles.toLocaleString()}`);
      if (h.temperature_c != null) bits.push(`${t("temp")}: ${h.temperature_c.toFixed(1)}°C`);
      if (h.wear_percent != null) bits.push(`${t("wearRemaining")}: ${h.wear_percent.toFixed(1)}%`);
      if (h.total_written_bytes != null) bits.push(`${t("written")}: ${fmtBytes(h.total_written_bytes)}`);
      if (h.total_read_bytes != null) bits.push(`${t("readTotal")}: ${fmtBytes(h.total_read_bytes)}`);
      if (h.bad_sectors != null && h.bad_sectors > 0) bits.push(`${t("badSectors")}: ${h.bad_sectors}`);
      if (h.uncorrectable_errors != null && h.uncorrectable_errors > 0) bits.push(`${t("uncorrectable")}: ${h.uncorrectable_errors}`);
      if (bits.length) healthHtml = `<div class="dim small">${bits.join(" · ")}</div>`;
    }
    row.innerHTML = `<div><div class="mount">${esc(d.device ? d.device + " — " : "")}${esc(d.mount)}</div>
        <div class="bar"><div class="fill" style="width:${Math.min(100, d.percent || 0)}%"></div></div>${healthHtml}</div>
      <div style="text-align:right"><b>${fmtPct(d.percent)}</b><br>
        <span class="dim small">${fmtBytes(d.used)} / ${fmtBytes(d.total)}</span><br>
        <span class="dim small">${t("io")}: ${fmtRate(d.read_bps)} ↓ ${fmtRate(d.write_bps)} ↑</span></div>`;
    diskBox.appendChild(row);
  });

  const procBody = document.querySelector("#procTable tbody");
  procBody.innerHTML = "";
  const procQ = $("procFilter")?.value || "";
  const procSort = $("procSort")?.value || "cpu";
  let procs = (host.processes || []).slice(0, 15);
  procs = procs.filter((p) => matchesQuery(procQ, p.name, p.pid));
  if (procSort === "mem") procs.sort((a, b) => b.mem_bytes - a.mem_bytes);
  else if (procSort === "name") procs.sort((a, b) => String(a.name).localeCompare(String(b.name)));
  else procs.sort((a, b) => b.cpu_percent - a.cpu_percent);
  setCount("procCount", procs.length, (host.processes || []).length);
  if (!procs.length) procBody.innerHTML = `<tr><td colspan="5" class="dim">${t("noResults")}</td></tr>`;
  procs.forEach((p) => {
    const tr = document.createElement("tr");
    tr.innerHTML = `<td>${p.pid}</td><td>${esc(p.name)}</td>
      <td>${p.cpu_percent.toFixed(1)}</td><td>${fmtBytes(p.mem_bytes)}</td>
      <td>${p.mem_percent.toFixed(1)}</td>`;
    procBody.appendChild(tr);
  });

  const docker = snap.docker || {};
  $("dockerSummary").textContent = docker.error
    ? `Docker: ${docker.error}`
    : `Docker ${docker.server_version || ""} · ${docker.containers_running ?? 0}/${docker.containers_total ?? 0} ${t("containers")} · ${docker.images ?? 0} images`;
  const contBody = $("contTable").querySelector("tbody");
  contBody.innerHTML = "";
  const conts = snap.containers || [];
  const contQ = $("contFilter")?.value || "";
  const contState = $("contStateFilter")?.value || "all";
  const shownConts = conts.filter((c) =>
    (contState === "all" || (c.state || "").toLowerCase() === contState) &&
    matchesQuery(contQ, c.name, c.id, c.image, (c.ports || []).join(" ")));
  setCount("contCount", shownConts.length, conts.length);
  if (!shownConts.length) {
    contBody.innerHTML = `<tr><td colspan="7" class="dim">${t("noResults")}</td></tr>`;
  }
  shownConts.forEach((c) => {
    const tr = document.createElement("tr");
    const stateCls = (c.state || "").toLowerCase();
    tr.innerHTML = `<td><b>${esc(c.name)}</b><br><span class="dim small">${esc(c.id)}</span></td>
      <td>${esc(c.image)}</td>
      <td><span class="pill ${stateCls}">${esc(c.state || "—")}</span><br>
        <span class="dim small">${esc(c.status || "")}</span></td>
      <td>${c.cpu_pct.toFixed(1)}</td>
      <td>${fmtBytes(c.mem_bytes)}${c.mem_limit ? ` / ${fmtBytes(c.mem_limit)}` : ""}<br>
        <span class="dim small">${c.mem_pct.toFixed(1)}%</span></td>
      <td class="ports-cell">${(c.ports || []).map(portLink).join("<br>") || "—"}</td>
      <td><div class="icon-grid">
        ${iconBtn("start", c.id, t("start"))}
        ${iconBtn("stop", c.id, t("stop"))}
        ${iconBtn("restart", c.id, t("restart"))}
        ${iconBtn("remove", c.id, t("remove"), "danger")}
      </div></td>`;
    contBody.appendChild(tr);
  });

  drawCpuMemChart(hist);
  drawGpuChart(hist);
  drawNetChart(hist);

  setCardState("cpuCard", cpu.total >= 90 ? "bad" : cpu.total >= 75 ? "warn" : "ok");
  setCardState("memCard", mem.percent >= 90 ? "bad" : mem.percent >= 80 ? "warn" : "ok");
  setCardState("gpuCard", !gpu ? "off" : gpu.temp_c >= 90 ? "bad" : gpu.temp_c >= 80 ? "warn" : "ok");
  setCardState("tempCard", (host.temps || []).some((tp) => tp.temp_c >= 85) ? "bad"
    : (host.temps || []).some((tp) => tp.temp_c >= 70) ? "warn" : "ok");
  setCardState("sysCard", "ok");
  setCardState("netCard", "ok");
  setCardState("diskCard", (host.disks || []).some((d) => d.percent >= 95) ? "bad"
    : (host.disks || []).some((d) => d.percent >= 85) ? "warn" : "ok");
  setCardState("contCard", docker.error ? "bad" : "ok");
  if (gpu) {
    setBar("gpuUtilBar", gpu.util_pct, "gpuUtilVal", fmtPct(gpu.util_pct));
    const memPct = gpu.mem_used_mib != null && gpu.mem_total_mib ? gpu.mem_used_mib / gpu.mem_total_mib * 100 : 0;
    setBar("gpuMemBar", memPct, "gpuMemVal", fmtPct(memPct));
    setBar("gpuTempBar", gpu.temp_c, "gpuTempVal", fmtTemp(gpu.temp_c));
    const powPct = gpu.power_w != null && gpu.power_limit_w ? gpu.power_w / gpu.power_limit_w * 100 : 0;
    setBar("gpuPowerBar", powPct, "gpuPowerVal", gpu.power_w != null ? gpu.power_w.toFixed(1) + " W" : "—");
  } else {
    ["gpuUtilBar", "gpuMemBar", "gpuTempBar", "gpuPowerBar"].forEach((id) => setBar(id, 0, null, null));
    ["gpuUtilVal", "gpuMemVal", "gpuTempVal", "gpuPowerVal"].forEach((id) => set(id, "—"));
  }
  $("lastUpdate").textContent = `${t("lastUpdate")}: ${new Date().toLocaleTimeString()}`;
}

/* ---------- tabs ---------- */
function switchTab(name) {
  document.querySelectorAll(".tab").forEach((b) => b.classList.toggle("active", b.dataset.tab === name));
  document.querySelectorAll(".tab-panel").forEach((p) => p.classList.toggle("hidden", p.id !== "tab-" + name));
  if (name === "images") loadImages();
  if (name === "volumes") loadVolumes();
  if (name === "networks") loadNetworks();
  if (name === "stacks") loadStacks();
  if (name === "events") loadEvents();
  if (name === "system") loadDf();
  if (name === "files") loadFiles(currentPath);
}
document.querySelectorAll(".tab").forEach((b) => b.addEventListener("click", () => switchTab(b.dataset.tab)));

/* ---------- auth ---------- */
let authed = false;
function showLogin() {
  const ov = $("loginOverlay");
  if (ov) ov.classList.remove("hidden");
  const btn = $("logoutBtn");
  if (btn) btn.classList.add("hidden");
}
function hideLogin() {
  const ov = $("loginOverlay");
  if (ov) ov.classList.add("hidden");
  const btn = $("logoutBtn");
  if (btn) btn.classList.remove("hidden");
}
function setUserChip(user, role) {
  const chip = $("userChip");
  if (!chip) return;
  if (user) {
    chip.textContent = user + (role ? " · " + role : "");
    chip.classList.remove("hidden");
  } else {
    chip.classList.add("hidden");
  }
}
async function fetchMe() {
  try {
    const r = await fetch("/api/me", { credentials: "same-origin" });
    if (r.ok) {
      const d = await r.json();
      setUserChip(d.user, d.role);
      return d;
    }
  } catch (e) {}
  return null;
}
async function probeAuth() {
  try {
    const r = await fetch("/api/snapshot", { credentials: "same-origin" });
    if (r.ok) { authed = true; hideLogin(); return true; }
  } catch (e) { /* fall through */ }
  authed = false; showLogin(); return false;
}
$("loginForm")?.addEventListener("submit", async (ev) => {
  ev.preventDefault();
  const token = $("loginToken").value;
  const err = $("loginError");
  try {
    const r = await fetch("/api/login", {
      method: "POST",
      credentials: "same-origin",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ token }),
    });
    if (r.ok) {
      authed = true; hideLogin(); $("loginToken").value = "";
      if (err) err.classList.add("hidden");
      const d = await r.json();
      setUserChip(d.user, d.role);
      connect(); loadFiles("/");
    } else {
      if (err) { err.textContent = t("loginError"); err.classList.remove("hidden"); }
    }
  } catch (e) {
    if (err) { err.textContent = t("loginError"); err.classList.remove("hidden"); }
  }
});
$("logoutBtn")?.addEventListener("click", async () => {
  try { await fetch("/api/logout", { method: "POST", credentials: "same-origin" }); } catch (e) {}
  authed = false;
  setUserChip(null, null);
  if (es) { es.close(); es = null; }
  showLogin();
});

/* ---------- SSE ---------- */
let es = null;
function setBadge(ok) {
  const badge = $("connBadge");
  if (!badge) return;
  badge.className = "status-pill " + (ok ? "ok" : "bad");
  const label = badge.querySelector("span:last-child");
  if (label) label.textContent = ok ? t("live") : t("disconnected");
}
function connect() {
  es = new EventSource("/api/stream");
  es.onmessage = (ev) => {
    try { renderAll(JSON.parse(ev.data)); setBadge(true); } catch (e) { /* ignore */ }
  };
  es.onerror = () => {
    setBadge(false);
    fetch("/api/snapshot", { credentials: "same-origin" }).then((r) => r.json()).then((snap) => renderAll(snap)).catch(() => {});
  };
}
probeAuth().then(async (ok) => { if (ok) { await fetchMe(); connect(); loadFiles("/"); } });

/* ---------- container actions ---------- */
document.getElementById("contTable").addEventListener("click", async (ev) => {
  const btn = ev.target.closest("button[data-act]");
  if (!btn) return;
  if (btn.dataset.act === "remove") {
    if (!(await safeConfirm(t("confirmTitle"), `Remove ${btn.dataset.id}?`, btn.dataset.id))) return;
  }
  btn.disabled = true;
  try {
    await api(`/api/containers/${btn.dataset.id}/${btn.dataset.act}`, { method: "POST" });
  } catch (e) { /* next snapshot will reflect state */ }
  setTimeout(() => { btn.disabled = false; }, 800);
});
$("createContainerBtn").addEventListener("click", async () => {
  const image = $("newImage").value.trim();
  if (!image) return;
  const ports = $("newPorts").value.trim();
  try {
    const r = await api("/api/containers", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        image,
        name: $("newName").value.trim() || undefined,
        ports: ports ? [ports] : undefined,
        restart_policy: "unless-stopped",
      }),
    });
    const data = await r.json();
    $("createMsg").textContent = `Created: ${data.id}`;
    $("newImage").value = ""; $("newName").value = ""; $("newPorts").value = "";
  } catch (e) {
    $("createMsg").textContent = "Create failed";
  }
});
$("inspectBtn").addEventListener("click", async () => {
  const id = $("detailId").value.trim();
  if (!id) return;
  try {
    const r = await api(`/api/containers/${encodeURIComponent(id)}`);
    $("detailOut").textContent = JSON.stringify(await r.json(), null, 2);
  } catch (e) { $("detailOut").textContent = "Inspect failed"; }
});
$("logsBtn").addEventListener("click", async () => {
  const id = $("detailId").value.trim();
  if (!id) return;
  try {
    const r = await api(`/api/containers/${encodeURIComponent(id)}/logs?tail=100`);
    $("detailOut").textContent = await r.text();
  } catch (e) { $("detailOut").textContent = "Logs failed"; }
});
$("renameBtn").addEventListener("click", async () => {
  const id = $("detailId").value.trim();
  const name = $("renameName").value.trim();
  if (!id || !name) return;
  try {
    await api(`/api/containers/${encodeURIComponent(id)}/rename`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ name }),
    });
    $("renameMsg").textContent = `${t("renamed")}: ${name}`;
    $("renameName").value = "";
  } catch (e) { $("renameMsg").textContent = "Rename failed"; }
});
$("execBtn").addEventListener("click", async () => {
  const id = $("detailId").value.trim();
  const cmd = $("execCmd").value.trim();
  const stdin = $("execStdin").value;
  if (!id || !cmd) return;
  try {
    const body = { cmd: cmd.split(/\s+/), tty: false };
    if (stdin) body.stdin = stdin;
    const r = await api(`/api/containers/${encodeURIComponent(id)}/exec`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    $("detailOut").textContent = await r.text();
  } catch (e) { $("detailOut").textContent = "Exec failed"; }
});
$("topBtn").addEventListener("click", async () => {
  const id = $("detailId").value.trim();
  if (!id) return;
  try {
    const r = await api(`/api/containers/${encodeURIComponent(id)}/top`);
    $("detailOut").textContent = JSON.stringify(await r.json(), null, 2);
  } catch (e) { $("detailOut").textContent = "Top failed"; }
});
$("statsBtn").addEventListener("click", async () => {
  const id = $("detailId").value.trim();
  if (!id) return;
  try {
    const r = await api(`/api/containers/${encodeURIComponent(id)}/stats`);
    $("detailOut").textContent = JSON.stringify(await r.json(), null, 2);
  } catch (e) { $("detailOut").textContent = "Stats failed"; }
});
$("duplicateBtn").addEventListener("click", async () => {
  const id = $("detailId").value.trim();
  if (!id) return;
  try {
    const r = await api(`/api/containers/${encodeURIComponent(id)}/duplicate`, {
      method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({}),
    });
    $("renameMsg").textContent = `Duplicated: ${(await r.json()).id}`;
  } catch (e) { $("renameMsg").textContent = "Duplicate failed"; }
});
$("updateBtn").addEventListener("click", async () => {
  const id = $("detailId").value.trim();
  if (!id) return;
  try {
    await api(`/api/containers/${encodeURIComponent(id)}/update`, {
      method: "POST", headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ restart_policy: "unless-stopped" }),
    });
    $("renameMsg").textContent = "Updated";
  } catch (e) { $("renameMsg").textContent = "Update failed"; }
});
$("pruneContainersBtn").addEventListener("click", async () => {
  if (!(await showConfirm(t("confirmTitle"), t("pruneConfirm"), false))) return;
  try { await api("/api/containers/prune", { method: "POST" }); $("pruneContainersMsg").textContent = t("pruned"); }
  catch (e) { $("pruneContainersMsg").textContent = "Prune failed"; }
});

/* ---------- images ---------- */
async function loadImages() {
  try {
    const data = await (await api("/api/images")).json();
    const tbody = $("imgTable").querySelector("tbody");
    tbody.innerHTML = "";
    const q = $("imgFilter")?.value || "";
    const tagF = $("imgTagFilter")?.value || "all";
    const shown = data.filter((img) =>
      (tagF === "all" || (tagF === "tagged" ? (img.repo_tags || []).length > 0 : (img.repo_tags || []).length === 0)) &&
      matchesQuery(q, img.id, (img.repo_tags || []).join(" "), (img.repo_digests || []).join(" ")));
    setCount("imgCount", shown.length, data.length);
    if (!shown.length) tbody.innerHTML = `<tr><td colspan="4" class="dim">${t("noResults")}</td></tr>`;
    shown.forEach((img) => {
      const tr = document.createElement("tr");
      tr.innerHTML = `<td><b>${esc((img.repo_tags || []).join(", ") || img.id)}</b><br><span class="dim small">${esc(img.id)}</span></td>
        <td>${fmtBytes(img.size)}</td><td>${fmtDate(img.created)}</td>
        <td><div class="icon-grid">${iconBtn("remove", img.id, t("remove"), "danger")}</div></td>`;
      tr.querySelector("button").onclick = async () => {
        if (!(await showConfirm(t("confirmTitle"), `Remove image ${img.id}?`, false))) return;
        try { await api(`/api/images/${img.id}/remove`, { method: "POST" }); loadImages(); } catch (e) {}
      };
      tbody.appendChild(tr);
    });
  } catch (e) {}
}
$("refreshImagesBtn").addEventListener("click", loadImages);
$("pruneImagesBtn").addEventListener("click", async () => {
  if (!(await showConfirm(t("confirmTitle"), t("pruneConfirm"), false))) return;
  try { await api("/api/images/prune", { method: "POST" }); $("pullMsg").textContent = t("pruned"); loadImages(); } catch (e) { $("pullMsg").textContent = "Prune failed"; }
});
$("inspectImageBtn").addEventListener("click", async () => {
  const id = $("inspectImageId").value.trim();
  if (!id) return;
  const out = $("inspectImageOut");
  out.classList.remove("hidden");
  try {
    const r = await api(`/api/images/${encodeURIComponent(id)}`);
    out.textContent = JSON.stringify(await r.json(), null, 2);
  } catch (e) { out.textContent = t("inspectFailed"); }
});
$("buildBtn").addEventListener("click", async () => {
  const dockerfile = $("buildDockerfile").value.trim();
  const tag = $("buildTag").value.trim();
  if (!dockerfile) return;
  $("buildMsg").textContent = "Building…";
  try {
    const r = await api("/api/images/build", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ dockerfile, tag: tag || undefined }),
    });
    if (!r.ok) throw new Error("build failed");
    $("buildMsg").textContent = "Built: " + (tag || "untagged");
    loadImages();
  } catch (e) { $("buildMsg").textContent = "Build failed"; }
});
$("pullBtn").addEventListener("click", async () => {
  const image = $("pullImage").value.trim();
  if (!image) return;
  $("pullMsg").textContent = "Pulling…";
  try {
    await api(`/api/images/pull?image=${encodeURIComponent(image)}`, { method: "POST" });
    $("pullMsg").textContent = "Pulled: " + image;
    loadImages();
  } catch (e) { $("pullMsg").textContent = "Pull failed"; }
});
$("historyImageBtn").addEventListener("click", async () => {
  const id = $("inspectImageId").value.trim();
  if (!id) return;
  const out = $("inspectImageOut");
  out.classList.remove("hidden");
  try {
    const r = await api(`/api/images/${encodeURIComponent(id)}/history`);
    out.textContent = JSON.stringify(await r.json(), null, 2);
  } catch (e) { out.textContent = t("inspectFailed"); }
});
$("pushImageBtn").addEventListener("click", async () => {
  const id = $("inspectImageId").value.trim();
  if (!id) return;
  try { await api(`/api/images/${encodeURIComponent(id)}/push`, { method: "POST" }); $("pullMsg").textContent = "Pushed: " + id; }
  catch (e) { $("pullMsg").textContent = "Push failed"; }
});
$("tagImageBtn").addEventListener("click", async () => {
  const id = $("inspectImageId").value.trim();
  const repo = $("tagRepo").value.trim();
  const tag = $("tagTag").value.trim();
  if (!id || !repo || !tag) return;
  try {
    await api(`/api/images/${encodeURIComponent(id)}/tag`, {
      method: "POST", headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ repo, tag }),
    });
    $("pullMsg").textContent = `Tagged: ${repo}:${tag}`;
    loadImages();
  } catch (e) { $("pullMsg").textContent = "Tag failed"; }
});
$("searchBtn").addEventListener("click", async () => {
  const q = $("searchQuery").value.trim();
  if (!q) return;
  const out = $("searchOut");
  out.classList.remove("hidden");
  try {
    const r = await api(`/api/registry/search?query=${encodeURIComponent(q)}`);
    out.textContent = JSON.stringify(await r.json(), null, 2);
  } catch (e) { out.textContent = "Search failed"; }
});

/* ---------- volumes ---------- */
async function loadVolumes() {
  try {
    const data = await (await api("/api/volumes")).json();
    const tbody = $("volTable").querySelector("tbody");
    tbody.innerHTML = "";
    const q = $("volFilter")?.value || "";
    const drv = $("volDriverFilter")?.value || "all";
    fillSelect("volDriverFilter", [...new Set(data.map((v) => v.driver).filter(Boolean))], true);
    const shown = data.filter((v) => (drv === "all" || v.driver === drv) && matchesQuery(q, v.name, v.driver, v.created_at));
    setCount("volCount", shown.length, data.length);
    if (!shown.length) tbody.innerHTML = `<tr><td colspan="4" class="dim">${t("noResults")}</td></tr>`;
    shown.forEach((v) => {
      const tr = document.createElement("tr");
      tr.innerHTML = `<td><b>${esc(v.name)}</b></td><td>${esc(v.driver)}</td>
        <td class="dim small">${esc(v.created_at)}</td>
        <td><div class="icon-grid">${iconBtn("remove", v.name, t("remove"), "danger")}</div></td>`;
      tr.querySelector("button").onclick = async () => {
        if (!(await showConfirm(t("confirmTitle"), `Remove volume ${v.name}?`, false))) return;
        try { await api(`/api/volumes/${encodeURIComponent(v.name)}`, { method: "POST" }); loadVolumes(); } catch (e) {}
      };
      tbody.appendChild(tr);
    });
  } catch (e) {}
}
$("refreshVolumesBtn").addEventListener("click", loadVolumes);
$("pruneVolumesBtn").addEventListener("click", async () => {
  if (!(await showConfirm(t("confirmTitle"), t("pruneConfirm"), false))) return;
  try { await api("/api/volumes/prune", { method: "POST" }); $("volumeMsg").textContent = t("pruned"); loadVolumes(); } catch (e) { $("volumeMsg").textContent = "Prune failed"; }
});
$("createVolumeBtn").addEventListener("click", async () => {
  const name = $("newVolume").value.trim();
  if (!name) return;
  try {
    await api("/api/volumes", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ name }),
    });
    $("volumeMsg").textContent = `Created: ${name}`;
    $("newVolume").value = "";
    loadVolumes();
  } catch (e) { $("volumeMsg").textContent = "Create failed"; }
});
$("inspectVolumeBtn").addEventListener("click", async () => {
  const name = $("newVolume").value.trim();
  if (!name) return;
  const out = $("inspectVolumeOut");
  out.classList.remove("hidden");
  try {
    const r = await api(`/api/volumes/${encodeURIComponent(name)}/inspect`);
    out.textContent = JSON.stringify(await r.json(), null, 2);
  } catch (e) { out.textContent = t("inspectFailed"); }
});

/* ---------- networks ---------- */
async function loadNetworks() {
  try {
    const data = await (await api("/api/networks")).json();
    const tbody = $("netTable").querySelector("tbody");
    tbody.innerHTML = "";
    const q = $("netTabFilter")?.value || "";
    const drv = $("netDriverFilter")?.value || "all";
    fillSelect("netDriverFilter", [...new Set(data.map((n) => n.driver).filter(Boolean))], true);
    const shown = data.filter((n) => (drv === "all" || n.driver === drv) && matchesQuery(q, n.name, n.id, n.driver));
    setCount("netTabCount", shown.length, data.length);
    if (!shown.length) tbody.innerHTML = `<tr><td colspan="4" class="dim">${t("noResults")}</td></tr>`;
    shown.forEach((n) => {
      const tr = document.createElement("tr");
      tr.innerHTML = `<td><b>${esc(n.name)}</b><br><span class="dim small">${esc(n.id)}</span></td>
        <td>${esc(n.driver)}</td><td>${n.containers}</td>
        <td><div class="icon-grid">${iconBtn("remove", n.id, t("remove"), "danger")}</div></td>`;
      tr.querySelector("button").onclick = async () => {
        if (!(await showConfirm(t("confirmTitle"), `Remove network ${n.name}?`, false))) return;
        try { await api(`/api/networks/${encodeURIComponent(n.id)}`, { method: "POST" }); loadNetworks(); } catch (e) {}
      };
      tbody.appendChild(tr);
    });
  } catch (e) {}
}
$("refreshNetworksBtn").addEventListener("click", loadNetworks);
$("pruneNetworksBtn").addEventListener("click", async () => {
  if (!(await showConfirm(t("confirmTitle"), t("pruneConfirm"), false))) return;
  try { await api("/api/networks/prune", { method: "POST" }); $("networkMsg").textContent = t("pruned"); loadNetworks(); } catch (e) { $("networkMsg").textContent = "Prune failed"; }
});
$("createNetworkBtn").addEventListener("click", async () => {
  const name = $("newNetwork").value.trim();
  if (!name) return;
  try {
    await api("/api/networks", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ name, driver: "bridge" }),
    });
    $("networkMsg").textContent = `Created: ${name}`;
    $("newNetwork").value = "";
    loadNetworks();
  } catch (e) { $("networkMsg").textContent = "Create failed"; }
});
$("inspectNetworkBtn").addEventListener("click", async () => {
  const name = $("newNetwork").value.trim();
  if (!name) return;
  const out = $("inspectNetworkOut");
  out.classList.remove("hidden");
  try {
    const r = await api(`/api/networks/${encodeURIComponent(name)}/inspect`);
    out.textContent = JSON.stringify(await r.json(), null, 2);
  } catch (e) { out.textContent = t("inspectFailed"); }
});
$("connectBtn").addEventListener("click", async () => {
  const network = $("newNetwork").value.trim();
  const container = $("connectContainer").value.trim();
  if (!network || !container) return;
  try {
    await api(`/api/networks/${encodeURIComponent(network)}/connect`, {
      method: "POST", headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ container }),
    });
    $("networkMsg").textContent = `Connected ${container} to ${network}`;
  } catch (e) { $("networkMsg").textContent = "Connect failed"; }
});

/* ---------- stacks ---------- */
async function loadStacks() {
  try {
    const data = await (await api("/api/stacks")).json();
    const box = $("stackList");
    box.innerHTML = "";
    const q = $("stackFilter")?.value || "";
    const st = $("stackStateFilter")?.value || "all";
    const shown = data.filter((s) =>
      (st === "all" || (s.containers || []).some((c) => (c.state || "").toLowerCase() === st)) &&
      matchesQuery(q, s.name, (s.containers || []).map((c) => c.name).join(" ")));
    setCount("stackCount", shown.length, data.length);
    if (!shown.length) box.innerHTML = `<p class="dim">${t("noResults")}</p>`;
    shown.forEach((s) => {
      const row = document.createElement("div");
      row.className = "stack-row";
      row.innerHTML = `<h3>${esc(s.name)}</h3>
        <div class="dim">${(s.containers || []).map((c) => `${esc(c.name)} (${esc(c.state)})`).join(" · ") || "—"}</div>
        <div class="icon-grid">
          ${iconBtn("start", s.name, t("start"))}
          ${iconBtn("stop", s.name, t("stop"))}
          ${iconBtn("restart", s.name, t("restart"))}
          ${iconBtn("remove", s.name, t("remove"), "danger")}
          ${iconBtn("edit", s.name, t("edit"))}
        </div>`;
      row.querySelectorAll("button").forEach((btn) => {
        btn.onclick = async () => {
          const act = btn.dataset.act;
          if (act === "edit") {
            try {
              const r = await api(`/api/stacks/${encodeURIComponent(s.name)}/yaml`);
              const data = await r.json();
              $("stackName").value = data.name;
              $("stackYaml").value = data.yaml;
              $("redeployChk").checked = true;
              $("deployMsg").textContent = `${t("edit")}: ${data.name}`;
            } catch (e) { $("deployMsg").textContent = "Edit failed"; }
            return;
          }
          if (act === "remove") {
            if (!(await safeConfirm(t("confirmTitle"), `Remove stack ${s.name}?`, null))) return;
          }
          try { await api(`/api/stacks/${encodeURIComponent(s.name)}/${act}`, { method: "POST" }); loadStacks(); }
          catch (e) {}
        };
      });
      box.appendChild(row);
    });
  } catch (e) {}
}
$("refreshStacksBtn").addEventListener("click", loadStacks);
$("deployBtn").addEventListener("click", async () => {
  const name = $("stackName").value.trim();
  const yaml = $("stackYaml").value;
  if (!name || !yaml) return;
  try {
    const r = await api("/api/stacks/deploy", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ name, yaml, redeploy: $("redeployChk")?.checked || false }),
    });
    const data = await r.json();
    $("deployMsg").textContent = `Created ${data.created.length} container(s)`;
    loadStacks();
  } catch (e) { $("deployMsg").textContent = "Deploy failed"; }
});
$("validateBtn").addEventListener("click", async () => {
  const yaml = $("stackYaml").value;
  if (!yaml) return;
  try {
    const r = await fetch("/api/stacks/validate", {
      method: "POST", credentials: "same-origin",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ yaml }),
    });
    const data = await r.json();
    $("validateMsg").textContent = data.ok
      ? `${t("validOk")}: ${data.services.join(", ")}`
      : `${t("validErrors")}: ${data.errors.join("; ")}`;
  } catch (e) { $("validateMsg").textContent = "Validate failed"; }
});

/* ---------- events ---------- */
async function loadEvents() {
  try {
    const data = await (await api("/api/events")).json();
    const tbody = $("eventsTable").querySelector("tbody");
    tbody.innerHTML = "";
    const q = $("evFilter")?.value || "";
    const ty = $("evTypeFilter")?.value || "all";
    const ac = $("evActionFilter")?.value || "all";
    fillSelect("evTypeFilter", [...new Set(data.map((e) => e.Type).filter(Boolean))], true);
    fillSelect("evActionFilter", [...new Set(data.map((e) => e.Action).filter(Boolean))], true);
    const shown = data.filter((e) =>
      (ty === "all" || e.Type === ty) && (ac === "all" || e.Action === ac) &&
      matchesQuery(q, e.Type, e.Action, e.timestamp, (e.Actor || {}).Name || "", (e.Actor || {}).ID || ""));
    setCount("evCount", shown.length, data.length);
    if (!shown.length) tbody.innerHTML = `<tr><td colspan="4" class="dim">${t("noResults")}</td></tr>`;
    shown.forEach((e) => {
      const tr = document.createElement("tr");
      const actor = e.Actor || {};
      tr.innerHTML = `<td class="dim small">${esc(e.timestamp || "")}</td>
        <td>${esc(e.Type || "")}</td><td>${esc(e.Action || "")}</td>
        <td>${esc(actor.Name || actor.ID || "")}</td>`;
      tbody.appendChild(tr);
    });
  } catch (e) {}
}
$("refreshEventsBtn").addEventListener("click", loadEvents);

/* ---------- system ---------- */
async function loadDf() {
  try {
    const r = await api("/api/system/df");
    $("dfOut").textContent = JSON.stringify(await r.json(), null, 2);
  } catch (e) { $("dfOut").textContent = "Disk usage failed"; }
}
$("refreshDfBtn").addEventListener("click", loadDf);
$("pruneSystemBtn").addEventListener("click", async () => {
  if (!(await showConfirm(t("confirmTitle"), t("pruneConfirm"), false))) return;
  try { await api("/api/system/prune", { method: "POST" }); $("pruneSystemMsg").textContent = t("pruned"); loadDf(); }
  catch (e) { $("pruneSystemMsg").textContent = "Prune failed"; }
});

/* ---------- files ---------- */
let currentPath = "/";
async function loadFiles(path) {
  try {
    const res = await fetch(`/api/files?path=${encodeURIComponent(path)}`, { credentials: "same-origin" });
    const data = await res.json();
    const err = $("filesError");
    if (data.error) {
      err.textContent = data.error;
      err.classList.remove("hidden");
    } else {
      err.classList.add("hidden");
    }
    currentPath = data.path || path;
    $("filesPath").value = currentPath;
    const crumbs = $("crumbs");
    crumbs.innerHTML = "";
    const parts = currentPath.split("/").filter(Boolean);
    const root = document.createElement("button");
    root.textContent = "/";
    root.onclick = () => loadFiles("/");
    crumbs.appendChild(root);
    parts.forEach((part, i) => {
      const sep = document.createElement("span");
      sep.textContent = "›";
      crumbs.appendChild(sep);
      const b = document.createElement("button");
      b.textContent = part;
      b.onclick = () => loadFiles("/" + parts.slice(0, i + 1).join("/"));
      crumbs.appendChild(b);
    });
    const grid = $("filesGrid");
    grid.innerHTML = "";
    const fQ = $("filesFilter")?.value || "";
    const fType = $("filesTypeFilter")?.value || "all";
    const shownEntries = (data.entries || []).filter((e) =>
      (fType === "all" || (fType === "dirs" ? e.is_dir : !e.is_dir)) && matchesQuery(fQ, e.name, e.path));
    setCount("filesCount", shownEntries.length, (data.entries || []).length);
    if (!shownEntries.length) {
      const empty = document.createElement("div");
      empty.className = "files-empty dim";
      empty.textContent = t("noResults");
      grid.appendChild(empty);
    }
    if (data.parent) {
      const up = document.createElement("button");
      up.className = "file-card file-card-up";
      up.innerHTML = `<span class="file-icon file-icon-up" aria-hidden="true">↑</span><span class="file-name">..</span><span class="file-meta">${t("dir")}</span>`;
      up.onclick = () => loadFiles(data.parent);
      grid.appendChild(up);
    }
    shownEntries.forEach((e) => {
      const card = document.createElement(e.is_dir ? "button" : "div");
      card.className = "file-card" + (e.is_dir ? " file-card-dir" : " file-card-file");
      const icon = e.is_dir
        ? `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M3 7a2 2 0 0 1 2-2h4l2 3h8a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7z"/></svg>`
        : `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M14 3h-9a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h9a2 2 0 0 0 2-2V7l-2-2z"/><path d="M12 3v4h4"/></svg>`;
      const meta = e.is_dir ? t("dir") : fmtBytes(e.size);
      const date = fmtDate(e.modified);
      card.innerHTML = `<span class="file-icon" aria-hidden="true">${icon}</span><span class="file-name">${esc(e.name)}${e.is_dir ? "/" : ""}</span><span class="file-meta">${meta}${date ? ` · ${date}` : ""}</span>`;
      if (e.is_dir) card.onclick = () => loadFiles(e.path);
      grid.appendChild(card);
    });
  } catch (e) {}
}
$("filesUp").addEventListener("click", () => {
  const parent = currentPath.split("/").slice(0, -1).join("/") || "/";
  loadFiles(parent);
});
$("filesGo").addEventListener("click", () => loadFiles($("filesPath").value || "/"));
$("filesPath").addEventListener("keydown", (e) => {
  if (e.key === "Enter") loadFiles(e.target.value || "/");
});

/* ---------- filter bindings ---------- */
bindFilter("netFilter", () => renderAll(lastSnapshot));
bindFilter("tempFilter", () => renderAll(lastSnapshot));
bindFilter("diskFilter", () => renderAll(lastSnapshot));
bindFilter("procFilter", () => renderAll(lastSnapshot));
bindFilter("procSort", () => renderAll(lastSnapshot));
bindFilter("contFilter", () => renderAll(lastSnapshot));
bindFilter("contStateFilter", () => renderAll(lastSnapshot));
bindFilter("imgFilter", () => loadImages());
bindFilter("imgTagFilter", () => loadImages());
bindFilter("volFilter", () => loadVolumes());
bindFilter("volDriverFilter", () => loadVolumes());
bindFilter("netTabFilter", () => loadNetworks());
bindFilter("netDriverFilter", () => loadNetworks());
bindFilter("stackFilter", () => loadStacks());
bindFilter("stackStateFilter", () => loadStacks());
bindFilter("evFilter", () => loadEvents());
bindFilter("evTypeFilter", () => loadEvents());
bindFilter("evActionFilter", () => loadEvents());
bindFilter("filesFilter", () => loadFiles(currentPath));
bindFilter("filesTypeFilter", () => loadFiles(currentPath));

/* ---------- clock ---------- */
setInterval(() => {
  $("clock").textContent = new Date().toLocaleTimeString();
}, 1000);
$("clock").textContent = new Date().toLocaleTimeString();

applyI18n();
