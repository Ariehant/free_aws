// Shared by every page: storage, DOM helpers and the engine loader.

const KEY = "stepwise.v1";
const root = document.documentElement;
export const base = root.dataset.base;
export const assets = root.dataset.assets;

const fresh = () => ({ v: 1, theme: "", answers: null, plan: null, known: [], done: {}, notes: {}, criteria: {}, calendar: null });

const isObject = (x) => x !== null && typeof x === "object" && !Array.isArray(x);
const strings = (x, max = 1000) =>
  Array.isArray(x) ? x.filter((s) => typeof s === "string" && s.length <= 200).slice(0, max) : [];
const count = (x, fallback = 0) => (Number.isFinite(x) && x >= 0 ? Math.floor(x) : fallback);
const text = (x, max = 500) => (typeof x === "string" ? x.slice(0, max) : "");

/** Rebuild saved or imported data field by field; anything unexpected is dropped. */
export function sanitize(raw) {
  const out = fresh();
  if (!isObject(raw)) return out;
  if (raw.theme === "light" || raw.theme === "dark") out.theme = raw.theme;
  out.known = strings(raw.known);
  if (isObject(raw.answers)) {
    const a = raw.answers;
    out.answers = {
      goals: strings(a.goals, 30),
      skills: strings(a.skills, 300),
      fields: strings(a.fields, 10),
      targets: strings(a.targets, 10),
      deeper: strings(a.deeper, 10),
      lacking: strings(a.lacking, 100),
      experience: ["none", "some", "work"].includes(a.experience) ? a.experience : "none",
      hours: Math.min(80, Math.max(0.5, Number(a.hours) || 5)),
      weeks: count(a.weeks) || null,
      access: a.access === "any" ? "any" : "free-only",
      purpose: ["projects", "employment", "certification", "research"].includes(a.purpose) ? a.purpose : "projects",
      label: text(a.label, 200),
    };
  }
  if (isObject(raw.plan) && Array.isArray(raw.plan.steps)) {
    const p = raw.plan;
    out.plan = {
      steps: p.steps.filter(isObject).slice(0, 500).map((s) => ({
        id: text(s.id, 200),
        kind: ["learn", "check", "project", "gap", "finish"].includes(s.kind) ? s.kind : "learn",
        item: text(s.item, 200),
        title: text(s.title),
        skills: strings(s.skills, 100),
        minutes: count(s.minutes),
        minutes_published: s.minutes_published === true,
        start_week: count(s.start_week, 1),
        end_week: count(s.end_week, 1),
        reasons: strings0(s.reasons),
        alternatives: strings(s.alternatives, 20),
      })),
      skills: strings(p.skills),
      mastered: strings(p.mastered),
      gaps: (Array.isArray(p.gaps) ? p.gaps : []).filter(isObject).map((g) => ({
        skill: text(g.skill, 200),
        reason: ["no-free-resource", "access-unverified", "no-resource"].includes(g.reason) ? g.reason : "no-resource",
        message: text(g.message, 1000),
        excluded: strings(g.excluded, 50),
      })),
      warnings: (Array.isArray(p.warnings) ? p.warnings : []).filter(isObject).map((w) => ({ code: text(w.code, 50), message: text(w.message, 1000) })),
      total_minutes: count(p.total_minutes),
      assumed_minutes: count(p.assumed_minutes),
      total_weeks: count(p.total_weeks),
    };
  }
  for (const [id, d] of entries(raw.done)) {
    if (isObject(d)) out.done[id] = { at: text(d.at, 30), title: text(d.title), kind: text(d.kind, 20), item: text(d.item, 200), skills: strings(d.skills, 100), minutes: count(d.minutes) };
  }
  for (const [id, n] of entries(raw.notes)) if (typeof n === "string" && n) out.notes[id] = n.slice(0, 5000);
  for (const [id, c] of entries(raw.criteria)) if (Array.isArray(c)) out.criteria[id] = c.filter(Number.isInteger).slice(0, 50);
  if (isObject(raw.calendar)) out.calendar = { start: text(raw.calendar.start, 10), time: text(raw.calendar.time, 5), days: (raw.calendar.days || []).filter?.((d) => Number.isInteger(d) && d >= 0 && d < 7) ?? [] };
  return out;
}
function strings0(x) {
  return Array.isArray(x) ? x.filter((s) => typeof s === "string").map((s) => s.slice(0, 1000)).slice(0, 20) : [];
}
function entries(x) {
  return isObject(x) ? Object.entries(x).filter(([k]) => k.length <= 200 && k !== "__proto__").slice(0, 3000) : [];
}

let memory = null;
export function load() {
  if (memory) return memory;
  try {
    memory = sanitize(JSON.parse(localStorage.getItem(KEY)));
  } catch {
    memory = fresh();
  }
  return memory;
}
/** Returns false when the browser refuses to store (private mode, full disk). */
export function save(change = {}) {
  memory = { ...load(), ...change };
  try {
    localStorage.setItem(KEY, JSON.stringify(memory));
    return true;
  } catch {
    say("Your browser is not letting this site store data, so progress will be lost when you leave.");
    return false;
  }
}
export function reset() {
  memory = { ...fresh(), theme: load().theme };
  save();
}
// Another tab may have changed progress.
addEventListener("storage", (e) => {
  if (e.key === KEY) memory = null;
});

/** Skills the learner has: self-reported plus those from finished learning. */
export function mastered(state = load()) {
  const out = new Set(state.known);
  for (const d of Object.values(state.done)) if (d.kind === "learn") d.skills.forEach((s) => out.add(s));
  return out;
}

export function setDone(step, on) {
  const done = { ...load().done };
  if (on) done[step.id] = { at: new Date().toISOString(), title: step.title, kind: step.kind, item: step.item, skills: step.skills, minutes: step.minutes };
  else delete done[step.id];
  return save({ done });
}

/** Build an element. Strings become text nodes, never markup. */
export function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v === null || v === undefined || v === false) continue;
    if (k.startsWith("on")) node.addEventListener(k.slice(2), v);
    else if (k === "class") node.className = v;
    else node.setAttribute(k, v === true ? "" : v);
  }
  node.append(...children.flat(Infinity).filter((c) => c !== null && c !== undefined && c !== false && c !== ""));
  return node;
}
export const $ = (sel, from = document) => from.querySelector(sel);
export const $$ = (sel, from = document) => [...from.querySelectorAll(sel)];

export function hours(minutes) {
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return h ? (m ? `${h} h ${m} min` : `${h} h`) : `${m} min`;
}
export const plural = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

/** Only plain https links leave this site. */
export function safeHref(url) {
  try {
    return new URL(url).protocol === "https:" ? url : null;
  } catch {
    return null;
  }
}

let live;
export function say(message) {
  live ??= document.body.appendChild(el("div", { class: "toast", role: "status" }));
  live.textContent = message;
  live.classList.add("show");
  clearTimeout(say.timer);
  say.timer = setTimeout(() => live.classList.remove("show"), 5000);
}

export function download(name, type, content) {
  const url = URL.createObjectURL(new Blob([content], { type }));
  const a = el("a", { href: url, download: name });
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

const cache = new Map();
export function data(path) {
  if (!cache.has(path)) {
    const p = fetch(`${assets}/data/${path}`).then((r) => {
      if (!r.ok) throw new Error(`Could not load ${path} (HTTP ${r.status})`);
      return r.json();
    });
    p.catch(() => cache.delete(path));
    cache.set(path, p);
  }
  return cache.get(path);
}
export const graph = () => data("graph.json");
/** Domain ids an id stands for: itself, or every part of a broad field. */
export const members = (g, id) => g.domains.filter((d) => d.id === id || d.family === id).map((d) => d.id);

export const shard = (domain) => data(`resources/${encodeURIComponent(domain)}.json`);

export class EngineError extends Error {
  constructor({ code, message }) {
    super(message);
    this.code = code;
  }
}
function open(json) {
  const r = JSON.parse(json);
  if (r.error) throw new EngineError(r.error);
  return r.ok;
}

let engine;
/** The WebAssembly engine, downloaded only when a page needs to compute. */
export function loadEngine() {
  engine ??= (async () => {
    const [mod, g] = await Promise.all([import("./engine/engine.js"), graph()]);
    await mod.default({ module_or_path: new URL("./engine/engine_bg.wasm", import.meta.url) });
    const raw = new mod.Engine(JSON.stringify(g));
    const loaded = new Set();
    return {
      needed: (req) => open(raw.needed(JSON.stringify(req))),
      async plan(req) {
        const want = open(raw.shards(JSON.stringify(req))).filter((d) => !loaded.has(d));
        const lists = await Promise.all(want.map(shard));
        lists.forEach((list, i) => {
          open(raw.add_shard(JSON.stringify(list)));
          loaded.add(want[i]);
        });
        return open(raw.plan(JSON.stringify(req)));
      },
      async calendar(plan, schedule) {
        // Links in calendar entries come from the catalog.
        const lists = await Promise.all(domainsOf(g, plan).filter((d) => !loaded.has(d)).map(shard));
        lists.forEach((l) => open(raw.add_shard(JSON.stringify(l))));
        return open(raw.calendar(JSON.stringify(plan), JSON.stringify(schedule)));
      },
      graph: (skills) => open(raw.graph(JSON.stringify(skills), base)),
    };
  })();
  engine.catch(() => (engine = undefined));
  return engine;
}
export function domainsOf(g, plan) {
  // An award step can belong to skills the learner already has.
  const skills = plan.steps.some((s) => s.kind === "finish") ? [...plan.skills, ...plan.mastered] : plan.skills;
  return [...new Set(skills.map((s) => g.skills[s]?.domain).filter(Boolean))];
}
/** Every resource that a plan could mention, by id. */
export async function resourcesFor(plan) {
  const g = await graph();
  const lists = await Promise.all(domainsOf(g, plan).map(shard));
  return new Map(lists.flat().map((r) => [r.id, r]));
}

export function toRequest(answers, state = load()) {
  const done = Object.values(state.done);
  return {
    goals: answers.goals,
    skills: answers.skills,
    known: [...mastered(state)],
    lacking: answers.lacking || [],
    completed_resources: done.filter((d) => d.kind === "learn" || d.kind === "finish").map((d) => d.item),
    completed_projects: done.filter((d) => d.kind === "project").map((d) => d.item),
    avoid: [],
    minutes_per_week: Math.round(answers.hours * 60),
    access: answers.access,
    purpose: answers.purpose,
    max_weeks: answers.weeks || null,
  };
}

$("#theme")?.addEventListener("click", () => {
  const dark = root.dataset.theme ? root.dataset.theme === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
  const theme = dark ? "light" : "dark";
  root.dataset.theme = theme;
  save({ theme });
});
