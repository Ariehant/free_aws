// Learning dashboard.
import { $, base, domainsOf, download, el, graph, hours, load, loadEngine, mastered, plural, reset, resourcesFor, sanitize, save, say, toRequest } from "./core.js";
import { stepNode, weeks } from "./steps.js";

const main = $("#dashboard");
let g;
let resources = new Map();

const DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

function next(state) {
  return state.plan?.steps.find((s) => s.kind !== "gap" && !state.done[s.id]);
}

function empty() {
  main.replaceChildren(
    el("p", { class: "lead" }, "You have not saved a path yet. Answer six short questions and it will appear here."),
    el("p", { class: "actions" }, el("a", { class: "button primary", href: `${base}/build/` }, "Build my path"), el("a", { class: "button", href: `${base}/paths/` }, "Browse prebuilt paths")),
    transfer(),
  );
}

function render() {
  const state = load();
  if (!state.plan) return empty();
  const { plan } = state;
  const steps = plan.steps.filter((s) => s.kind !== "gap");
  const open = steps.filter((s) => !state.done[s.id]);
  const left = open.reduce((n, s) => n + s.minutes, 0);
  const upcoming = next(state);
  const ctx = { graph: g, resources, onchange: () => render() };
  const pace = state.answers?.hours || 5;
  const sections = [];
  sections.push(el("p", { class: "lead" }, state.answers?.label || "Your path"));
  sections.push(el("div", { class: "overall" },
    el("label", { for: "overall" }, `${steps.length - open.length} of ${plural(steps.length, "step")} done`),
    el("progress", { id: "overall", max: Math.max(1, steps.length), value: steps.length - open.length }),
    el("p", {}, open.length ? `About ${hours(left)} left: ${plural(Math.max(1, Math.ceil(left / 60 / pace)), "week")} at ${pace} hours a week.` : "Everything in this path is done.")));
  if (upcoming) {
    sections.push(el("section", { class: "next", "aria-labelledby": "next-h" },
      el("h2", { id: "next-h" }, "Your next step"),
      el("ol", { class: "route single" }, stepNode(upcoming, ctx))));
  } else {
    sections.push(el("section", { class: "next" }, el("h2", {}, "Path finished"),
      el("p", {}, "Pick a harder goal, or go deeper in the same subject. What you have learned is kept."),
      el("p", { class: "actions" }, el("a", { class: "button primary", href: `${base}/build/` }, "Choose what is next"))));
  }
  const projects = open.filter((s) => s.kind === "project");
  if (projects.length) {
    sections.push(el("section", {}, el("h2", {}, "Projects ahead"),
      el("ul", { class: "plain" }, projects.map((p) => el("li", {}, el("a", { href: `${base}/projects/${p.item}/` }, p.title), ` · ${weeks(p)} · ${hours(p.minutes)}`)))));
  }
  sections.push(skillProgress(state));
  sections.push(el("section", {}, el("h2", {}, "Whole path"),
    el("p", { class: "actions" }, el("a", { class: "button", href: `${base}/build/` }, "Change goal or answers"), el("button", { type: "button", onclick: regenerate }, "Rebuild from what I know now")),
    el("details", { class: "map-toggle", ontoggle: drawMap }, el("summary", {}, "Skill map")),
    el("ol", { class: "route" }, plan.steps.map((s) => stepNode(s, ctx)))));
  const finished = Object.entries(state.done).filter(([id]) => !plan.steps.some((s) => s.id === id));
  if (finished.length) {
    sections.push(el("section", {}, el("h2", {}, "Finished earlier"),
      el("ul", { class: "plain" }, finished.map(([, d]) => el("li", {}, `${d.title} · ${d.at.slice(0, 10)}`)))));
  }
  sections.push(calendar(state), transfer());
  // Rebuilding the page must not throw keyboard users back to the top.
  const focus = document.activeElement?.closest("[data-step]")?.dataset.step;
  main.replaceChildren(...sections);
  if (focus) (main.querySelector(`.next input[type=checkbox]`) || main.querySelector("a, button"))?.focus({ preventScroll: true });
}

function skillProgress(state) {
  const have = mastered(state);
  const all = [...new Set([...state.plan.mastered, ...state.plan.skills])].filter((s) => g.skills[s]);
  const groups = Map.groupBy ? Map.groupBy(all, (s) => g.skills[s].domain) : all.reduce((m, s) => m.set(g.skills[s].domain, [...(m.get(g.skills[s].domain) || []), s]), new Map());
  const known = (s) => have.has(s) || state.plan.mastered.includes(s);
  return el("section", {}, el("h2", {}, "Progress by skill"),
    el("p", {}, `${all.filter(known).length} of ${plural(all.length, "skill")}. A skill counts once you finish the step that teaches it.`),
    [...groups].map(([domain, list]) => {
      const n = list.filter(known).length;
      const id = `p-${domain}`;
      return el("details", { class: "skillgroup" },
        el("summary", {}, el("span", { id }, `${g.domains.find((d) => d.id === domain)?.name}: ${n} of ${list.length}`), el("progress", { "aria-labelledby": id, max: list.length, value: n })),
        el("ul", { class: "ticks" }, list.map((s) => el("li", { class: known(s) ? "yes" : "no" }, el("a", { href: `${base}/skills/${s}/` }, g.skills[s].name), known(s) ? " (have it)" : ""))));
    }));
}

async function drawMap(event) {
  const box = event.target;
  if (!box.open || box.children.length > 1) return;
  const state = load();
  const holder = el("div", { class: "graph-box", tabindex: 0, role: "region", "aria-label": "Skill map, scrolls sideways" });
  box.append(holder);
  try {
    const [{ mountGraph }, engine] = await Promise.all([import("./map.js"), loadEngine()]);
    mountGraph(holder, engine.graph([...new Set([...state.plan.mastered, ...state.plan.skills])]), state.plan);
  } catch (e) {
    holder.replaceChildren(el("p", {}, `The map could not be drawn. ${e.message}`));
  }
}

async function regenerate() {
  const state = load();
  if (!state.answers) return say("Answer the builder questions first.");
  try {
    const engine = await loadEngine();
    const plan = await engine.plan(toRequest(state.answers, state));
    save({ plan });
    resources = await resourcesFor(plan);
    render();
    say("Path rebuilt. Finished steps were kept and left out of the new list.");
  } catch (e) {
    say(e.message);
  }
}

function calendar(state) {
  const today = new Date();
  const local = `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, "0")}-${String(today.getDate()).padStart(2, "0")}`;
  const saved = state.calendar || { start: local, time: "19:00", days: [0, 2, 5] };
  const form = el("form", { class: "inline-form", onsubmit: makeCalendar },
    el("label", {}, "First day", el("input", { type: "date", name: "start", required: true, value: saved.start < local ? local : saved.start })),
    el("label", {}, "Start time", el("input", { type: "time", name: "time", required: true, value: saved.time || "19:00" })),
    el("fieldset", {}, el("legend", {}, "Study days"),
      DAYS.map((d, i) => {
        const input = el("input", { type: "checkbox", name: "day", value: i });
        input.checked = saved.days.includes(i);
        return el("label", {}, input, ` ${d}`);
      })),
    el("button", {}, "Download calendar (.ics)"));
  return el("section", { id: "calendar" }, el("h2", {}, "Put it in your calendar"), el("p", {}, "Creates study sessions for the steps you have left. Works with Google, Apple and Outlook calendars."), form);
}

async function makeCalendar(event) {
  event.preventDefault();
  const f = new FormData(event.target);
  const state = load();
  const days = f.getAll("day").map(Number);
  const [h, m] = String(f.get("time")).split(":").map(Number);
  const steps = state.plan.steps.filter((s) => !state.done[s.id]);
  save({ calendar: { start: f.get("start"), time: f.get("time"), days } });
  try {
    const engine = await loadEngine();
    const text = await engine.calendar({ ...state.plan, steps }, {
      start: f.get("start"),
      weekdays: days,
      start_minute: h * 60 + m,
      minutes_per_week: Math.round((state.answers?.hours || 5) * 60),
      stamp: `${new Date().toISOString().slice(0, 19).replace(/[-:]/g, "")}Z`,
    });
    download("study-plan.ics", "text/calendar", text);
    say("Calendar file downloaded.");
  } catch (e) {
    say(e.message);
  }
}

function transfer() {
  const file = el("input", { type: "file", accept: "application/json,.json", id: "import", onchange: importFile });
  return el("section", {}, el("h2", {}, "Your data"),
    el("p", {}, "Everything here is stored in this browser only. Export it to keep a copy or move to another device."),
    el("p", { class: "actions" },
      el("button", { type: "button", onclick: () => download("stepwise-progress.json", "application/json", JSON.stringify(load(), null, 2)) }, "Export progress"),
      el("button", { type: "button", class: "danger", onclick: () => {
        if (confirm("Delete your path, progress and notes from this browser? This cannot be undone.")) {
          reset();
          render();
        }
      } }, "Delete everything")),
    el("label", { for: "import" }, "Import progress from a file"), file);
}

async function importFile(event) {
  const file = event.target.files[0];
  if (!file) return;
  try {
    if (file.size > 5_000_000) throw new Error("That file is too large to be a progress export.");
    const raw = JSON.parse(await file.text());
    if (raw?.v !== 1) throw new Error("That file is not a progress export from this site.");
    const incoming = sanitize(raw);
    const now = load();
    const has = now.plan || Object.keys(now.done).length;
    if (has && !confirm("Replace the progress in this browser with the file?")) return;
    save(incoming);
    await start();
    say("Progress imported.");
  } catch (e) {
    say(e instanceof SyntaxError ? "That file is not valid JSON." : e.message);
  } finally {
    event.target.value = "";
  }
}

async function start() {
  const { plan } = load();
  if (plan) {
    g = await graph();
    if (domainsOf(g, plan).length) resources = await resourcesFor(plan);
  }
  render();
}
start().catch((e) => main.replaceChildren(el("p", { class: "notice warn", role: "alert" }, `Your path could not be shown. ${e.message}`), transfer()));
