// A tiny stand-in for window.__TAURI__ so the page can be looked at in an ordinary browser. Not the real engine.
const song = (id, title, key, parts, arr) => ({ id, kind: "SNG", title, key, detail: "", signals: 4, background: "moving", parts: [...new Set(arr)],
  slides: arr.map(l => ({ label: l, text: parts[l] })) });
const P1 = { V1: "Amazing grace! How sweet the sound\nThat saved a wretch like me!\nI once was lost, but now am found,\nWas blind, but now I see.",
  V2: "'Twas grace that taught my heart to fear,\nAnd grace my fears relieved;\nHow precious did that grace appear\nThe hour I first believed.", C: "Morgen over het water,\nmorgen over het land." };
let items = [
  { id: "h1", kind: "HEAD", title: "Welcome", slides: [] },
  { id: "i1", kind: "SLD", title: "Announcements", key: null, detail: "loop", signals: 0, background: "plain", parts: [],
    slides: ["Welcome!\nCoffee is ready in the hall.", "Choir practice\nWednesday, half past seven"].map(text => ({ label: null, text })) },
  song("i2", "Amazing Grace", "G", P1, ["V1", "V2", "C", "V1", "C"]),
  song("i3", "Morgen over het water", "D", P1, ["V1", "C", "V2", "C"]),
];
const songs = Array.from({ length: 5000 }, (_, i) => ({ id: "s" + i, title: "Song number " + i + (i % 7 ? "" : " with a rather long title for the row"), author: "made up", key: "CDEFGAB"[i % 7] }));
let live = null, cleared = [], cover = null, rev = 1, nextId = 10;
const flat = () => items.flatMap(it => it.slides.map((_, index) => ({ item: it.id, index })));
const at = p => items.find(i => i.id === p.item).slides[p.index];
const pos = p => flat().findIndex(x => p && x.item === p.item && x.index === p.index);
const ptr = p => p && { item: p.item, index: p.index, title: items.find(i => i.id === p.item).title, label: at(p).label, text: at(p).text };
function view() {
  const f = flat(), i = pos(live), cur = live && ptr(live);
  const it = live && items.find(x => x.id === live.item);
  return { revision: rev, service: "Sunday 10:00", items, live: cur && { ...cur, aside: null }, next: f[i + 1] ? ptr(f[i + 1]) : (live ? null : f[0] ? ptr(f[0]) : null),
    cleared, cover, can_restore: cleared.length > 0 || !!cover, background: live && !cleared.includes("background") ? it.background : null };
}
const subs = { state: [], "measure-key": [] };
const emit = n => subs[n].forEach(f => f({ payload: n === "state" ? view() : null }));
const move = (list, id, before) => { const it = list.splice(list.findIndex(x => x.id === id), 1)[0]; list.splice(before ? list.findIndex(x => x.id === before) : list.length, 0, it); };
const cmds = {
  go() { const f = flat(), i = pos(live); if (f[i + 1]) live = f[i + 1]; },
  back() { const f = flat(), i = pos(live); if (i > 0) live = f[i - 1]; },
  to_slide: c => { live = { item: c.item, index: c.index }; },
  to_part: c => { const it = items.find(x => x.id === live?.item), i = it?.slides.findIndex(s => s.label === c.label); if (i < 0 || !it) throw "No part " + c.label + " in this song."; live = { item: it.id, index: i }; },
  clear: c => { const all = ["slide", "background", "overlay", "message"]; cleared = c.layer === "all" ? (cleared.length >= 4 ? [] : all) : cleared.includes(c.layer) ? cleared.filter(x => x !== c.layer) : [...cleared, c.layer]; },
  restore() { cleared = []; cover = null; },
  cover: c => { cover = cover === c.what ? null : c.what; },
  add_song: c => { const s = songs.find(x => x.id === c.song); items.splice(c.before ? items.findIndex(x => x.id === c.before) : items.length, 0, song("n" + nextId++, s.title, s.key, P1, ["V1", "V2", "C"])); rev++; },
  move_item: c => { move(items, c.item, c.before); rev++; },
};
const calls = {
  state: () => view(),
  cmd: ({ cmd: c }) => { const f = cmds[c.cmd]; if (!f) throw "Unknown command."; f(c); emit("state"); },
  search: ({ q }) => q ? songs.filter(s => s.title.toLowerCase().includes(q.toLowerCase())) : songs,
  picture: ({ screen }) => {
    const [w, h] = screen === "room" ? [640, 200] : [640, 360], px = new Uint8ClampedArray(w * h * 4), t = Date.now() / 20;
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const o = (y * w + x) * 4; px[o] = 20 + 20 * Math.sin((x + t) / 60); px[o + 1] = 40 + y / 6; px[o + 2] = 70 + 30 * Math.sin((y + t) / 40); px[o + 3] = 255; }
    return px.buffer;
  },
  open_screen: ({ screen }) => { window.open("index.html?screen=" + screen, "_blank", "width=960,height=300"); },
  painted: () => {},
};
window.__TAURI__ = {
  core: { invoke: (n, a) => new Promise((ok, no) => setTimeout(() => { try { ok(calls[n](a)); } catch (e) { no(e); } }, 0)) },
  event: { listen: (n, f) => { subs[n].push(f); return Promise.resolve(() => {}); } },
};
