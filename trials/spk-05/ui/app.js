// CMVERSE trial window (SPK-05). It draws `state` and sends commands; it holds no presentation logic.
const invoke = (n, a) => window.__TAURI__.core.invoke(n, a);
const listen = (n, f) => window.__TAURI__.event.listen(n, e => f(e.payload));
const MAC = /Mac/.test(navigator.platform || navigator.userAgent);
const SOLO = new URLSearchParams(location.search).get("screen");
const root = document.documentElement;
root.classList.add(/Windows/.test(navigator.userAgent) ? "win" : "mac");
const $ = id => document.getElementById(id);
const h = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; };
const tog = (e, c, on) => e.classList.toggle(c, !!on);
const first = t => { const s = (t || "").replace(/\s+/g, " ").trim(); return s.length > 34 ? s.slice(0, 34).trimEnd() + "…" : s; };
const words = (o, sep = " ") => o ? [o.label, first(o.text)].filter(Boolean).join(sep) : "";

let view = null, chosen = null, builtChosen = null, prepare = false, selSlide = null, pendingAdd = null, lastKey = "", rowsOf = new Map();
const rows = [], cells = [], chips = [];
const count = it => it.slides.length + (it.slides.length === 1 ? " slide" : " slides");
const itemById = id => view.items.find(i => i.id === id);

// ---- text that fits: the widest line is measured with the slide font, so nothing is cut off
const ctx = document.createElement("canvas").getContext("2d");
const fits = new Map();
function fit(text, w, hh, max) {          // returns a size in cqw; w, hh = the box in cqw
  const k = `${text}|${w}|${hh}|${max}`;
  if (!fits.has(k)) {
    ctx.font = '600 100px system-ui, "Segoe UI", sans-serif';
    const lines = text.split("\n");
    const em = Math.max(...lines.map(l => ctx.measureText(l).width)) / 100 || 1;
    fits.set(k, Math.min(w * 0.88 / em, hh / (lines.length * 1.25), max));
  }
  return fits.get(k);
}
function setTxt(el, text, w, hh, max) {
  if (el._t === text) return;
  el._t = text; el.textContent = text; if (text) el.style.fontSize = fit(text, w, hh, max) + "cqw";
}

// ---- messages and commands
const HINT = `Space = Go, ← = Back, ${MAC ? "⌘" : "Ctrl+"}F = find`;
let msgTimer;
function say(t, bad) {
  const m = $("msg"); m.textContent = t; tog(m, "bad", bad); clearTimeout(msgTimer);
  if (bad) msgTimer = setTimeout(() => say(HINT), 6000);
}
async function cmd(c) {
  if (pendPart) { clearTimeout(pendPart.t); pendPart = null; say(HINT); }   // a part still waiting for its digit never comes after a newer command
  try { await invoke("cmd", { cmd: c }); return true; }
  catch (e) { pendingAdd = null; say(String(e), true); return false; }
}
const goSlide = (item, index) => cmd({ cmd: "to_slide", item, index });

// ---- state in
function onState(v) {
  const prev = view; view = v;
  if (v.live?.aside) v.live.label = v.live.aside;   // a part the arrangement leaves out (LIV-02)
  let rebuilt = !prev || prev.revision !== v.revision;
  if (rebuilt) buildService();
  if (!chosen || !itemById(chosen)) chosen = v.live?.item ?? v.items.find(i => i.kind !== "HEAD")?.id ?? null;
  else if (prev?.live && chosen === prev.live.item && v.live && v.live.item !== prev.live.item) chosen = v.live.item;
  if (pendingAdd) {                       // Enter in the search field: choose the song just added
    const nu = v.items.find(i => !pendingAdd.has(i.id)); if (nu) chosen = nu.id; pendingAdd = null;
  }
  if (rebuilt || chosen !== builtChosen) buildMid();
  update();
  if (!SOLO) afterPaint();
}
function update() {
  markService(); markMid(); markGo(); markKeys(); paintScreens(); signals(); pictures();
  const L = view.live, n = L ? itemById(L.item)?.slides.length : 0;
  $("sr").textContent = (L ? `Live: ${L.title}, ${L.label || "slide " + (L.index + 1)}, ${L.index + 1} of ${n}.` : "Nothing is live.") +
    (view.cover ? ` ${view.cover} is on.` : "") + (view.cleared.length ? ` Cleared: ${view.cleared.join(", ")}.` : "");
  $("svc-name").textContent = view.service; $("svc-n").textContent = view.items.filter(i => i.kind !== "HEAD").length + " items";
}

// ---- the service list
function buildService() {
  const ul = $("svc-list"); ul.textContent = ""; rows.length = 0; rowsOf = new Map();
  view.items.forEach((it, idx) => {
    const li = h("li", it.kind === "HEAD" ? "ihead" : "item"); li.dataset.id = it.id;
    const r = { it, li, idx }; rowsOf.set(it.id, li);
    if (it.kind === "HEAD") li.textContent = it.title;
    else {
      const b = r.b = h("button"), t = h("span", "t"); r.prog = h("em", "m");
      const d = [it.key, count(it), it.detail, it.signals ? "♪" + it.signals : ""].filter(Boolean).join(" · ");
      t.append(h("b", "", it.title), h("small", "m", d));
      b.append(h("span", "k m", it.kind), t, r.prog); li.append(b);
      b.onclick = () => { showTab(0); choose(it.id); };
    }
    rows.push(r); ul.append(li);
  });
}
function markService() {
  const L = view.live, liveIdx = L ? view.items.findIndex(i => i.id === L.item) : -1;
  for (const r of rows) {
    if (!r.b) continue;
    const isL = L?.item === r.it.id, isC = r.it.id === chosen;
    tog(r.li, "live", isL); tog(r.li, "chosen", isC); tog(r.li, "past", liveIdx >= 0 && r.idx < liveIdx);
    r.prog.textContent = isL ? `${L.index + 1}/${r.it.slides.length}` : "";
    if (isL) r.li.style.setProperty("--p", (L.index + 1) / r.it.slides.length * 100 + "%");
    isL ? r.b.setAttribute("aria-current", "true") : isC ? r.b.setAttribute("aria-current", "location") : r.b.removeAttribute("aria-current");
    r.b.setAttribute("aria-label", `${r.it.kind} ${r.it.title}${isL ? ", live" : ""}${isC ? ", chosen" : ""}`);
  }
}
function choose(id) {
  if (id === chosen) return;
  chosen = id; buildMid(); markService(); markMid();
  rowsOf.get(id)?.scrollIntoView({ block: "nearest" });
}
function stepChoice(d) {
  const list = rows.filter(r => r.b), i = list.findIndex(r => r.it.id === chosen);
  const n = list[Math.max(0, Math.min(list.length - 1, i + d))]; if (n) choose(n.it.id);
}
const afterChosenId = () => view.items[view.items.findIndex(i => i.id === chosen) + 1]?.id ?? null;

// ---- the middle: title bar, arrangement, slide cells
function buildMid() {
  builtChosen = chosen; selSlide = null;
  const it = chosen && itemById(chosen), arr = $("arr"), grid = $("grid");
  arr.textContent = ""; arr.hidden = !it?.slides.some(s => s.label); grid.textContent = ""; cells.length = 0; chips.length = 0;
  if (!it) { $("mid-title").textContent = "Nothing chosen"; return; }
  $("mid-title").textContent = it.title;
  $("mid-meta").textContent = [it.key && "key " + it.key, it.detail, count(it)].filter(Boolean).join(" · ");
  it.slides.forEach((s, i) => {
    if (s.label) {                          // one chip per part in the arrangement
      const b = h("button", "m", s.label); b.onclick = () => goSlide(it.id, i); b.setAttribute("aria-label", "Go live to " + s.label);
      chips.push({ b, start: i }); arr.append(b);
    }
    const c = h("button", "cell"), head = h("span", "ch"), nm = h("span", "nm", s.label || ""), word = h("i", "word");
    nm.append(word);
    head.append(h("b", "m", i + 1), nm, h("i", "m", (s.label || "").replace(/^([A-Z])(\d*)$/, "$1 $2").trim()));
    const pic = h("span", "pic"), p = h("span", "txt"); pic.append(p); pic.dataset.bg = it.background; setTxt(p, s.text, 92, 46, 7);
    c.append(head, pic, h("span", "strip")); c.setAttribute("role", "listitem");
    c.onclick = () => { if (prepare) { selSlide = i; markMid(); } else goSlide(it.id, i); };
    cells.push({ c, word, label: s.label }); grid.append(c);
  });
  padEmpty(); markMid();
  if (view.live?.item === chosen) scrollLive();
}
let lastCols = 0;
function padEmpty() {
  const grid = $("grid"); grid.querySelectorAll(".empty").forEach(e => e.remove());
  const cols = getComputedStyle(grid).gridTemplateColumns.split(" ").length || 4; lastCols = cols;
  const total = Math.ceil(Math.max(12, cells.length) / cols) * cols;
  for (let i = cells.length; i < total; i++) {
    const e = h("div", "cell empty"), head = h("span", "ch"); head.append(h("b", "m", i + 1));
    e.append(head, h("span", "pic")); e.setAttribute("aria-hidden", "true"); grid.append(e);
  }
}
new ResizeObserver(() => { if (!$("p-service").hidden && cells.length) { const c = getComputedStyle($("grid")).gridTemplateColumns.split(" ").length; if (c !== lastCols) padEmpty(); } }).observe($("grid"));
function scrollLive() { cells[view.live.index]?.c.scrollIntoView({ block: "nearest" }); }
function markMid() {
  const L = view.live, N = view.next, onL = L?.item === chosen, onN = N?.item === chosen;
  cells.forEach((x, i) => {
    const live = onL && i === L.index, next = onN && i === N.index;
    tog(x.c, "live", live); tog(x.c, "next", next); tog(x.c, "past", onL && i < L.index); tog(x.c, "sel", prepare && selSlide === i);
    x.word.textContent = live ? (L.aside ? "LIVE: " + L.aside : "LIVE") : next ? "NEXT" : "";
    live ? x.c.setAttribute("aria-current", "true") : prepare && selSlide === i ? x.c.setAttribute("aria-current", "location") : x.c.removeAttribute("aria-current");
    x.c.setAttribute("aria-label", `Slide ${i + 1}${x.label ? ", " + x.label : ""}${live ? ", live" : next ? ", next" : ""}`);
  });
  chips.forEach((x, k) => {
    const end = chips[k + 1]?.start ?? cells.length, on = onL && L.index >= x.start && L.index < end;
    tog(x.b, "on", on); on ? x.b.setAttribute("aria-current", "true") : x.b.removeAttribute("aria-current");
  });
  $("golive").hidden = !(L && L.item !== chosen);
  const key = L ? L.item + ":" + L.index : "";
  if (key !== lastKey) { lastKey = key; if (onL) scrollLive(); }
}
$("golive").onclick = () => { if (view.live) { choose(view.live.item); scrollLive(); } };

// ---- the songs list (content-visibility keeps 5000 rows light)
let songsLoaded = false;
async function loadSongs() {
  if (songsLoaded) return; songsLoaded = true;
  try {
    const list = await invoke("search", { q: "" }), f = document.createDocumentFragment();
    for (const s of list) {
      const li = h("li"), b = h("button", "btn", "Add"); li.dataset.song = s.id;
      b.setAttribute("aria-label", "Add " + s.title); b.onclick = () => addSong(s.id);
      li.append(h("span", "t", s.title), h("span", "a", s.author), h("span", "sk m", s.key || ""), b); f.append(li);
    }
    $("songs").append(f); $("songs-n").textContent = list.length + " songs";
  } catch (e) { songsLoaded = false; say(String(e), true); }
}
const addSong = (id, before = afterChosenId(), pick = false) => {
  if (pick) pendingAdd = new Set(view.items.map(i => i.id));
  return cmd({ cmd: "add_song", song: id, before });
};

// ---- dragging: an item within the service, a song into it, with a line where it will land
// Pointer events, not HTML drag and drop: that does not start from a button in WebKit, and Tauri on Windows takes it away
// as soon as files from Explorer have to be dropped too.
const svc = $("svc-list");
let drag = null, dropBefore = null;
const clearDrop = () => { svc.classList.remove("drop-end"); svc.querySelector(".drop-top")?.classList.remove("drop-top"); };
function endDrag() { clearDrop(); drag?.ghost?.remove(); drag = null; }
document.addEventListener("pointerdown", e => {
  if (SOLO || e.button || e.target.closest(".songs .btn")) return;
  const song = e.target.closest("[data-song]"), item = e.target.closest("#svc-list li[data-id]"), el = song || item;
  if (el) drag = { el, song: song?.dataset.song, item: item?.dataset.id, x: e.clientX, y: e.clientY };
});
document.addEventListener("pointermove", e => {
  if (!drag || (!drag.ghost && Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 5)) return;
  if (!drag.ghost) { drag.ghost = h("div", "ghost", drag.el.querySelector("b, .t")?.textContent ?? drag.el.textContent); document.body.append(drag.ghost); }
  drag.ghost.style.transform = `translate(${e.clientX + 10}px, ${e.clientY + 6}px)`;
  clearDrop();
  const r = svc.getBoundingClientRect();
  drag.over = e.clientX >= r.left && e.clientX < r.right && e.clientY >= r.top && e.clientY < r.bottom;
  if (!drag.over) return;
  if (e.clientY < r.top + 30) svc.scrollTop -= 12; else if (e.clientY > r.bottom - 30) svc.scrollTop += 12;
  const li = document.elementFromPoint(e.clientX, e.clientY)?.closest("#svc-list li"), q4 = li?.getBoundingClientRect();
  dropBefore = !li ? null : e.clientY < q4.top + q4.height / 2 ? li.dataset.id : li.nextElementSibling?.dataset.id ?? null;
  dropBefore ? rowsOf.get(dropBefore)?.classList.add("drop-top") : svc.classList.add("drop-end");
});
document.addEventListener("pointerup", () => {
  const d = drag; if (!d) return;
  endDrag(); if (!d.ghost) return;
  // the click that follows this release chooses nothing
  const eat = e => { e.stopPropagation(); e.preventDefault(); };
  document.addEventListener("click", eat, { capture: true, once: true }); setTimeout(() => document.removeEventListener("click", eat, true), 0);
  if (!d.over) return;
  if (d.song) { addSong(d.song, dropBefore, true); if (q.value) closeSearch(); }
  else if (d.item !== dropBefore) cmd({ cmd: "move_item", item: d.item, before: dropBefore });
});
document.addEventListener("pointercancel", endDrag);

// ---- search field and results
const q = $("q");
let seq = 0, res = [], sel = 0;
const hint = () => { $("q-hint").textContent = q.value || document.activeElement === q ? "" : MAC ? "⌘F" : "Ctrl+F"; };
function showRes() {
  const box = $("res"); box.textContent = ""; box.hidden = !res.length; q.setAttribute("aria-expanded", String(res.length > 0));
  res.forEach((s, i) => {
    const d = h("div"); d.id = "r" + i; d.setAttribute("role", "option"); d.setAttribute("aria-selected", String(i === sel));
    d.dataset.song = s.id;
    d.append(h("span", "t", s.title), h("span", "a", s.author), h("span", "m s", s.key || ""));
    d.onclick = () => pickResult(i); box.append(d);
  });
  q.setAttribute("aria-activedescendant", res.length ? "r" + sel : ""); hint();
}
q.addEventListener("input", async () => {
  const n = ++seq; if (!q.value.trim()) { res = []; return showRes(); }
  try { const r = await invoke("search", { q: q.value }); if (n === seq) { res = r.slice(0, 50); sel = 0; showRes(); } }
  catch (e) { say(String(e), true); }
});
function pickResult(i) { const s = res[i]; if (!s) return; closeSearch(); addSong(s.id, afterChosenId(), true); }
function closeSearch() { seq++; q.value = ""; res = []; showRes(); q.blur(); }
function fieldKey(e) {
  if (e.key === "Escape") { e.preventDefault(); closeSearch(); }
  else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault(); if (res.length) { sel = (sel + (e.key === "ArrowDown" ? 1 : res.length - 1)) % res.length; showRes(); $("r" + sel)?.scrollIntoView({ block: "nearest" }); }
  } else if (e.key === "Enter") { e.preventDefault(); pickResult(sel); }
}
q.addEventListener("focus", () => { hint(); say("Enter adds the song after the chosen item"); });
q.addEventListener("blur", () => { hint(); say(HINT); });

// ---- the bottom keys and the GO block
const KEYS = [
  ["all", "Clear all", "F1", { cmd: "clear", layer: "all" }], ["slide", "Slide", "F2", { cmd: "clear", layer: "slide" }],
  ["background", "Background", "F3", { cmd: "clear", layer: "background" }], ["overlay", "Overlay", "F4", { cmd: "clear", layer: "overlay" }],
  ["message", "Message", "F5", { cmd: "clear", layer: "message" }], ["logo", "Logo", "L", { cmd: "cover", what: "logo" }, "gap"],
  ["black", "Black", ".", { cmd: "cover", what: "black" }], ["back", "Back", "←", { cmd: "back" }, "gap"]];
const keyEls = {};
for (const [id, name, hot, c, cls] of KEYS) {
  const b = h("button", "key " + (cls || "")), t = h("b", "", name), sm = h("small", "m"); b.append(t, sm); $("keys").append(b);
  b.onclick = () => cmd(c); keyEls[id] = { b, t, sm, hot };
}
function markKeys() {
  const cl = view.cleared, L = view.live, all = cl.length >= 4;
  const set = (id, state, sub, name) => {
    const k = keyEls[id]; k.b.dataset.s = state; k.sm.textContent = (sub ? sub + " · " : "") + k.hot;
    if (name) k.t.textContent = name; k.b.setAttribute("aria-label", `${name || k.t.textContent}${state === "red" ? ", on" : ""}`);
  };
  set("all", all ? "red" : "", all ? "cleared" : "", all ? "Restore" : "Clear all");
  const layer = (id, on, what) => set(id, cl.includes(id) ? "red" : on ? "on" : "", cl.includes(id) ? "cleared" : on ? what : "—");
  layer("slide", !!L, L?.label || (L ? "on" : ""));
  layer("background", !!L && !!view.background, view.background);
  layer("overlay", false); layer("message", false);
  set("logo", view.cover === "logo" ? "red" : "", view.cover === "logo" ? "covering" : "");
  set("black", view.cover === "black" ? "red" : "", view.cover === "black" ? "covering" : "");
  keyEls.back.b.dataset.s = ""; keyEls.back.sm.textContent = "←";
}
function markGo() {
  const L = view.live, N = view.next, it = L && itemById(L.item);
  $("go-where").textContent = L ? `${L.title} · ${L.index + 1} of ${it?.slides.length ?? "?"}` : "Nothing live";
  $("go-now").textContent = L ? words(L) : "—";
  $("go-next").textContent = N ? "Next: " + words(N) : "End of the service";
  $("go-btn").setAttribute("aria-label", "Go. " + $("go-next").textContent);
}

// ---- the screens: Room, Stream, Stage
const SC = { room: ["Room", "3840 × 1200", 640, 200, 3.2], stream: ["Stream", "NDI · alpha", 640, 360, 16 / 9], stage: ["Stage", "", 640, 360, 16 / 9] };
const screens = {}, pend = {};
function mkScreen(name, host) {
  const [title, dim, w, hh, ar] = SC[name], s = screens[name] = { name };
  host.className = "scr"; host.style.setProperty("--ar", ar);
  const head = h("div", "ch"), t = h("span", "", title); if (dim) t.append(h("em", "m", dim));
  s.st = h("i", "m st"); head.append(t, s.st);
  const pv = s.pv = h("button", "pv " + name); pv.setAttribute("aria-label", `${title}, open large`);
  if (!SOLO) pv.onclick = () => invoke("open_screen", { screen: name }).catch(e => say(String(e), true));
  s.cv = h("canvas"); s.cv.width = w; s.cv.height = hh; s.cv.setAttribute("aria-hidden", "true");
  s.txt = h("span", "txt"); pv.append(s.cv);
  if (name === "stage") {
    const hd = h("span", "hd m"); s.lab = h("span"); s.clk = h("span"); hd.append(s.lab, s.clk); s.nx = h("span", "nx"); pv.append(hd, s.txt, s.nx);
  } else pv.append(s.txt);
  host.append(head, pv);
}
function paintScreens() {
  const L = view.live, N = view.next, cov = view.cover, cl = view.cleared, it = L && itemById(L.item);
  for (const s of Object.values(screens)) {
    const stage = s.name === "stage", covered = !stage && cov, cleared = !stage && cl.length > 0;
    if (covered) s.pv.dataset.cov = cov; else delete s.pv.dataset.cov;
    if (!stage && cl.includes("background")) s.pv.dataset.bg = "off"; else delete s.pv.dataset.bg;
    s.st.textContent = covered ? (cov === "black" ? "Black" : "Logo") : cleared ? "Cleared: " + cl.join(", ") : L ? "on" : "idle";
    s.st.className = "m st " + (covered || cleared ? "red" : L ? "on" : "");
    const text = covered || !L || (!stage && cl.includes("slide")) ? "" : L.text;
    if (s.name === "room") setTxt(s.txt, text, 94, 27, 9);
    else if (s.name === "stream") setTxt(s.txt, text, 88, 17, 4.2);
    else {
      setTxt(s.txt, text, 92, 24, 6); setTxt(s.nx, N?.text || "", 92, 10, 3.2);
      s.lab.textContent = L ? `${L.label || ""} · ${L.index + 1}/${it?.slides.length ?? "?"}` : ""; s.clk.textContent = clockText();
    }
    s.pv.setAttribute("aria-label", `${SC[s.name][0]}, ${s.st.textContent}, open large`);
  }
}
const toBytes = b => b instanceof ArrayBuffer ? new Uint8ClampedArray(b) : Uint8ClampedArray.from(b);
async function pic(name) {            // never two requests for one screen at once
  if (pend[name]) return; pend[name] = true;
  try {
    const s = screens[name], px = toBytes(await invoke("picture", { screen: name })), w = s.cv.width;
    s.cv.getContext("2d").putImageData(new ImageData(px, w, px.length / 4 / w), 0, 0);
  } catch { /* the screen keeps its last picture */ } finally { pend[name] = false; }
}
let timer = null;
function pictures() {          // once after each state; every 100 ms only while the background moves
  for (const n in screens) pic(n);
  const mv = view.background === "moving";
  if (mv && !timer) timer = setInterval(() => { for (const n in screens) pic(n); }, 100);
  if (!mv && timer) { clearInterval(timer); timer = null; }
}
function signals() {
  const L = view.live, name = L ? L.label || "slide " + (L.index + 1) : "";
  $("sig1").textContent = L ? `${L.label ? "part " : ""}${name} → CMDMX cue “${name}”` : "—";
  $("sig2").textContent = L ? `/cmverse/slide ${L.index + 1} "${name}"` : "";
}

// ---- the top bar, the rail, the clock
const TABS = ["Service", "Songs", "Media", "Layouts", "Screens", "Control"], railBtns = [];
TABS.forEach((t, i) => {
  const b = h("button"); b.append(t, h("small", "m", (MAC ? "⌘" : "Ctrl+") + (i + 1))); b.onclick = () => showTab(i); railBtns.push(b); $("rail").append(b);
});
function showTab(i) {
  railBtns.forEach((b, k) => k === i ? b.setAttribute("aria-current", "page") : b.removeAttribute("aria-current"));
  $("p-service").hidden = i !== 0; $("p-songs").hidden = i !== 1; $("p-other").hidden = i < 2;
  if (i >= 2) $("other-h").textContent = TABS[i];
  if (i === 1) loadSongs();
  if (i === 0 && view) padEmpty();
}
function toggle(id, f) { const b = $(id); b.onclick = () => { const on = b.getAttribute("aria-pressed") !== "true"; b.setAttribute("aria-pressed", String(on)); f(on); }; }
toggle("t-prepare", on => { prepare = on; selSlide = null; markMid(); say(on ? "Prepare: a click chooses, Enter makes it live" : HINT); });
toggle("t-rehearse", on => { $("rehearsal").hidden = !on; });
toggle("t-day", on => tog(root, "day", on));
const clockText = () => new Date().toLocaleTimeString("en-GB");
setInterval(() => { const t = clockText(); $("clock").textContent = t; if (screens.stage) screens.stage.clk.textContent = t; }, 1000);
$("clock").textContent = clockText();

// ---- keys
const inField = t => t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.isContentEditable);
let pendPart = null;
const labelFor = (L, n, parts) => (n === 1 && L !== "V" ? [L, L + 1] : [L + n]).find(x => parts.includes(x));
function toPart(L, n) {
  const parts = (view.live && itemById(view.live.item)?.parts) || [], label = labelFor(L, n, parts);
  label ? cmd({ cmd: "to_part", label }) : say(`This song has no part ${L}${n}`, true);
}
function flushPart(n = 1) { if (!pendPart) return; clearTimeout(pendPart.t); const L = pendPart.L; pendPart = null; say(HINT); toPart(L, n); }
function partKey(k) {
  if (pendPart && /^[0-9]$/.test(k)) return flushPart(+k);
  if (!/^[vcbpte]$/i.test(k)) return false;
  flushPart();
  const L = k.toUpperCase(), parts = (view.live && itemById(view.live.item)?.parts) || [], have = parts.filter(p => p[0] === L);
  if (!have.length) say(`This song has no part ${L}`, true);
  else if (have.length === 1) cmd({ cmd: "to_part", label: have[0] });
  else { pendPart = { L, t: setTimeout(flushPart, 700) }; say(`${L}: press a number, or wait for ${L}1`); }
  return true;
}
const FKEYS = { F1: "all", F2: "slide", F3: "background", F4: "overlay", F5: "message" };
document.addEventListener("keydown", e => {
  if (SOLO || !view) return;
  const mod = e.metaKey || e.ctrlKey;
  if (mod && !e.altKey) {
    if (/^[1-6]$/.test(e.key)) { e.preventDefault(); showTab(+e.key - 1); }
    else if (e.key.toLowerCase() === "f") { e.preventDefault(); q.focus(); q.select(); }
    return;
  }
  if (inField(e.target)) return e.target === q ? fieldKey(e) : undefined;
  const k = e.key, stop = () => e.preventDefault();
  if (k === "Escape" && drag) return endDrag();
  if (k === " " || k === "ArrowRight" || k === "PageDown") { stop(); if (!e.repeat) cmd({ cmd: "go" }); }
  else if (k === "ArrowLeft" || k === "PageUp") { stop(); if (!e.repeat) cmd({ cmd: "back" }); }
  else if (k === "ArrowDown" || k === "ArrowUp") { stop(); stepChoice(k === "ArrowDown" ? 1 : -1); }
  else if (k === "Enter") { if (!e.target.closest?.("button") && prepare && selSlide != null) { stop(); goSlide(chosen, selSlide); } }
  else if (FKEYS[k]) { stop(); keyEls[FKEYS[k]].b.click(); }
  else if (e.altKey) return;
  else if (k === ".") keyEls.black.b.click();
  else if (k.toLowerCase() === "l") keyEls.logo.b.click();
  else if (partKey(k)) stop();
});
document.addEventListener("keyup", e => { if (e.key === " " && !inField(e.target)) e.preventDefault(); });   // no click on a focused button
document.addEventListener("click", e => { const b = e.target.closest?.("button"); if (b && e.detail > 0) b.blur(); });  // a mouse click leaves no focus
document.addEventListener("contextmenu", e => e.preventDefault());
$("go-btn").onclick = () => cmd({ cmd: "go" });

// ---- measuring: report a finished paint; the program can ask for a key press
function afterPaint() {
  requestAnimationFrame(() => setTimeout(() => invoke("painted", { at: performance.timeOrigin + performance.now() }).catch(() => {}), 0));
}

// ---- start
if (SOLO) {
  document.body.classList.add("solo"); $("solo").hidden = false;
  mkScreen(SC[SOLO] ? SOLO : "room", $("solo"));
} else {
  mkScreen("room", $("scr-room")); mkScreen("stream", $("scr-stream")); mkScreen("stage", $("scr-stage"));
  listen("measure-key", () => document.dispatchEvent(new KeyboardEvent("keydown", { key: " ", code: "Space", bubbles: true })));
  showTab(0); say(HINT); showRes();
}
listen("state", onState);
onState(await invoke("state"));
