// Course explorer: loads only the subject files that a search needs.
import { $, base, el, graph, hours, plural, members, safeHref, shard } from "./core.js";
import { ACCESS, EARNS } from "./steps.js";

const form = $("#filters");
const out = $("#results");
const summary = $("#count");
const PAGE = 40;
const LEVEL = { beginner: "Beginner", intermediate: "Intermediate", advanced: "Advanced" };
let g;
let limit = PAGE;
let run = 0;

const fields = () => Object.fromEntries([...new FormData(form)].filter(([, v]) => v));
const language = (code) => {
  try {
    return new Intl.DisplayNames(["en"], { type: "language" }).of(code);
  } catch {
    return code;
  }
};

/** Everything a goal needs, so "role" filters follow the graph, not tags. */
function goalSkills(id) {
  const seen = new Set();
  const goal = g.goals.find((x) => x.id === id);
  const stack = [...(goal?.skills || []), ...(goal?.projects || []).flatMap((p) => g.projects[p]?.skills || [])];
  while (stack.length) {
    const s = stack.pop();
    if (seen.has(s)) continue;
    seen.add(s);
    stack.push(...(g.skills[s]?.requires || []));
  }
  return seen;
}

function card(r) {
  const domains = [...new Set(r.skills.map((s) => g.skills[s]?.domain))].filter(Boolean);
  const retired = r.status !== "active";
  const url = safeHref(r.url);
  return el("li", { class: `card ${retired ? "retired" : ""}` },
    el("p", { class: "meta" }, el("span", {}, r.kindLabel), el("span", {}, LEVEL[r.level]), el("span", {}, r.minutes ? hours(r.minutes) : "Duration not confirmed"),
      el("span", { class: `badge ${r.access}` }, ACCESS[r.access]), r.own_account && el("span", { class: "badge billable" }, "Uses your AWS account"), r.awards && el("span", { class: "badge award" }, EARNS[r.awards]), retired && el("span", { class: "badge unverified" }, r.status)),
    el("h3", {}, url && !retired ? el("a", { href: url, rel: "noopener" }, r.title) : r.title),
    r.status_note ? el("p", {}, r.status_note) : "",
    r.outcomes?.length ? el("ul", {}, r.outcomes.map((o) => el("li", {}, o))) : "",
    el("p", {}, "Teaches ", r.skills.map((s, i) => [i ? ", " : "", el("a", { href: `${base}/skills/${s}/` }, g.skills[s]?.name || s)]).flat()),
    r.prerequisites?.length ? el("p", {}, "Know first: ", r.prerequisites.map((s, i) => [i ? ", " : "", el("a", { href: `${base}/skills/${s}/` }, g.skills[s]?.name || s)]).flat()) : "",
    el("p", { class: "fine" }, domains.map((d) => g.domains.find((x) => x.id === d)?.name).join(" · "), r.verified_on ? ` · checked ${r.verified_on}` : ""));
}

const KINDS = { course: "Course", lab: "Lab", "learning-plan": "Learning plan", assessment: "Assessment", documentation: "Documentation", workshop: "Workshop", game: "Game-based" };

const parts = (f) => members(g, f.domain);

function matches(r, f, goal) {
  const skills = r.skills.map((s) => g.skills[s]).filter(Boolean);
  if (f.domain && !skills.some((s) => parts(f).includes(s.domain))) return false;
  if (f.area && !skills.some((s) => s.area === f.area && (!f.domain || parts(f).includes(s.domain)))) return false;
  if (f.level && r.level !== f.level) return false;
  if (f.kind && r.kind !== f.kind) return false;
  if (f.access && r.access !== f.access) return false;
  if (f.earns && r.awards !== f.earns) return false;
  if (f.service && !r.services?.includes(f.service)) return false;
  if (f.language && !r.languages.includes(f.language)) return false;
  if (f.time && !(r.minutes && r.minutes <= Number(f.time))) return false;
  if (goal && !r.skills.some((s) => goal.has(s))) return false;
  if (!f.account && r.own_account && f.noaccount) return false;
  if (f.q) {
    const hay = [r.title, r.kindLabel, ...(r.services || []), ...(r.outcomes || []), ...skills.flatMap((s) => [s.name, s.area, s.summary])].join(" ").toLowerCase();
    return f.q.toLowerCase().split(/\s+/).filter(Boolean).every((w) => hay.includes(w));
  }
  return true;
}

function options(select, values, label = (v) => v) {
  const now = select.value;
  const first = select.options[0];
  select.replaceChildren(first, ...[...values].sort((a, b) => label(a).localeCompare(label(b))).map((v) => el("option", { value: v }, label(v))));
  if (values.has(now)) select.value = now;
}

async function search() {
  const mine = ++run;
  const f = fields();
  history.replaceState(null, "", Object.keys(f).length ? `?${new URLSearchParams(f)}` : location.pathname);
  const areas = new Set(Object.values(g.skills).filter((s) => f.domain && parts(f).includes(s.domain)).map((s) => s.area));
  options(form.area, areas);
  form.area.disabled = !f.domain;
  try {
    const lists = await Promise.all((f.domain ? parts(f) : g.domains.map((d) => d.id)).map(shard));
    // A newer search started while this one was loading.
    if (mine !== run) return;
    const all = [...new Map(lists.flat().map((r) => [r.id, { ...r, kindLabel: KINDS[r.kind] }])).values()];
    options(form.service, new Set(all.flatMap((r) => r.services || [])));
    options(form.language, new Set(all.flatMap((r) => r.languages)), language);
    const goal = f.goal ? goalSkills(f.goal) : null;
    const q = (f.q || "").toLowerCase();
    const rank = (r) => (r.status !== "active" ? 9 : q && r.title.toLowerCase().includes(q) ? 0 : 1) * 10 + ["beginner", "intermediate", "advanced"].indexOf(r.level);
    const hits = all.filter((r) => matches(r, fields(), goal)).sort((a, b) => rank(a) - rank(b) || a.title.localeCompare(b.title));
    summary.textContent = hits.length ? `${plural(hits.length, "result")}` : "Nothing matches. Remove a filter, or try a broader word.";
    out.replaceChildren(...hits.slice(0, limit).map(card));
    const more = $("#more");
    more.hidden = hits.length <= limit;
    more.textContent = `Show ${Math.min(PAGE, hits.length - limit)} more`;
  } catch (e) {
    summary.textContent = `The catalog could not be loaded. ${e.message}`;
  }
}

g = await graph();
for (const [k, v] of new URLSearchParams(location.search)) {
  const field = form.elements[k];
  if (!field) continue;
  if (field.type === "checkbox") field.checked = true;
  else {
    // Values for menus filled later are kept by adding them up front.
    if (field.tagName === "SELECT" && ![...field.options].some((o) => o.value === v)) field.add(new Option(v, v));
    field.value = v;
  }
}
let timer;
form.addEventListener("input", () => {
  clearTimeout(timer);
  timer = setTimeout(() => {
    limit = PAGE;
    search();
  }, 150);
});
form.addEventListener("submit", (e) => e.preventDefault());
form.addEventListener("reset", () => setTimeout(search));
$("#more").addEventListener("click", () => {
  limit += PAGE;
  search();
});
search();
