// Guided path builder.
import { $, $$, base, el, graph, hours, load, loadEngine, mastered, plural, resourcesFor, save, say, toRequest } from "./core.js";
import { stepNode } from "./steps.js";

const form = $("#builder");
const parts = $$("fieldset.question", form);
const result = $("#result");
const params = new URLSearchParams(location.search);
let at = 0;
let g;

const checked = (name) => $$(`input[name=${name}]:checked`, form).map((i) => i.value);
const LEVELS = ["beginner", "intermediate", "advanced"];

function subjectSkills() {
  const domain = $("#subject").value;
  const level = LEVELS.indexOf($("#subject-level").value);
  if (!domain) return [];
  return Object.values(g.skills).filter((s) => s.domain === domain && LEVELS.indexOf(s.level) <= level).map((s) => s.id);
}

function answers() {
  const names = checked("goal").map((id) => g.goals.find((x) => x.id === id)?.name).filter(Boolean);
  if ($("#subject").value) names.push(`${$("#subject").selectedOptions[0].text} (${$("#subject-level").value})`);
  return {
    goals: checked("goal"),
    skills: subjectSkills(),
    experience: checked("experience")[0] || "none",
    hours: Number($("#hours").value),
    weeks: Number($("#weeks").value) || null,
    access: checked("access")[0] || "free-only",
    purpose: checked("purpose")[0] || "projects",
    label: names.join(" + "),
  };
}

function problem(index) {
  const a = answers();
  if (index === 0 && !a.goals.length && !a.skills.length) return "Choose at least one goal or subject.";
  if (index === 3 && !(a.hours >= 0.5 && a.hours <= 80)) return "Enter between half an hour and 80 hours a week.";
  if (index === 3 && $("#weeks").value && !(a.weeks >= 1 && a.weeks <= 520)) return "Enter a number of weeks between 1 and 520, or leave it empty.";
  return "";
}

function show(index, focus = true) {
  at = Math.max(0, Math.min(parts.length - 1, index));
  parts.forEach((p, i) => (p.hidden = i !== at));
  $("#back").hidden = at === 0;
  $("#next").hidden = at === parts.length - 1;
  $("#create").hidden = at !== parts.length - 1;
  $("#where").textContent = `Question ${at + 1} of ${parts.length}`;
  $("#progress").value = at + 1;
  $("#problem").textContent = "";
  if (focus) $("legend", parts[at]).focus();
}

/** Skills someone with this experience is assumed to have. Shown, never hidden. */
function presumed(experience) {
  if (experience === "none") return () => false;
  if (experience === "some") return (s) => s.domain === "foundations" && s.level === "beginner";
  return (s) => s.level === "beginner" && ["foundations", "compute", "storage", "networking", "security", "operations", "cost"].includes(s.domain) || s.id === "aws-cli-sdk";
}

let askedFor = "";
async function askSkills() {
  const a = answers();
  const key = JSON.stringify([a.goals, a.skills, a.experience]);
  if (key === askedFor) return;
  const box = $("#known");
  box.replaceChildren(el("p", {}, "Working out what this goal needs…"));
  const engine = await loadEngine();
  const ids = engine.needed({ goals: a.goals, skills: a.skills, minutes_per_week: 60 });
  const have = mastered();
  const guess = presumed(a.experience);
  const groups = new Map();
  for (const id of ids) {
    const s = g.skills[id];
    if (!groups.has(s.domain)) groups.set(s.domain, []);
    groups.get(s.domain).push(s);
  }
  box.replaceChildren(
    ...[...groups].map(([domain, list]) =>
      el("fieldset", { class: "group" },
        el("legend", {}, g.domains.find((d) => d.id === domain)?.name || domain),
        list.map((s) => {
          const input = el("input", { type: "checkbox", name: "known", value: s.id });
          input.checked = have.has(s.id) || guess(s);
          return el("label", { class: "choice small" }, input, el("span", {}, el("b", {}, s.name), el("small", {}, `I can ${s.check}.`)));
        }))));
  askedFor = key;
}

async function go(step) {
  const issue = step > 0 ? problem(at) : "";
  if (issue) {
    $("#problem").textContent = issue;
    return;
  }
  show(at + step);
  if (at === 2) {
    try {
      await askSkills();
    } catch (e) {
      failed(e);
    }
  }
}

function failed(error) {
  const links = checked("goal").map((id) => g?.goals.find((x) => x.id === id)).filter(Boolean);
  result.replaceChildren(
    el("div", { class: "notice warn", role: "alert" },
      el("p", {}, el("b", {}, "The path could not be built. "), error.message),
      el("p", {}, links.length ? "The prebuilt version is ready now: " : "Prebuilt paths work without this step: ",
        links.length ? links.map((l) => [el("a", { href: `${base}/paths/${l.id}/` }, l.name), " "]) : el("a", { href: `${base}/paths/` }, "all prebuilt paths"))));
  result.hidden = false;
}

async function create(event) {
  event?.preventDefault();
  const bad = [0, 3].find((i) => problem(i));
  if (bad !== undefined) {
    show(bad);
    $("#problem").textContent = problem(bad);
    return;
  }
  const a = answers();
  const button = $("#create");
  button.disabled = true;
  try {
    // If question three was skipped by a deep link, keep earlier knowledge.
    const known = askedFor ? checked("known") : load().known;
    const engine = await loadEngine();
    const plan = await engine.plan(toRequest(a, { ...load(), known }));
    await draw(plan, a, known);
  } catch (e) {
    failed(e);
  } finally {
    button.disabled = false;
  }
}

async function draw(plan, a, known) {
  const resources = await resourcesFor(plan);
  const learn = plan.steps.filter((s) => s.kind === "learn").length;
  const projects = plan.steps.filter((s) => s.kind === "project").length;
  const start = () => {
    if (save({ plan, answers: a, known })) location.href = `${base}/my/`;
  };
  const buttons = (extra = "") =>
    el("p", { class: `actions ${extra}` },
      plan.steps.length > 0 && el("button", { type: "button", class: "primary", onclick: start }, "Save and start this path"),
      el("button", { type: "button", onclick: () => { show(0); form.scrollIntoView(); } }, "Change my answers"));
  const title = el("h2", { tabindex: -1 }, a.label);
  const map = el("details", {}, el("summary", {}, "See how the skills connect"));
  map.addEventListener("toggle", async () => {
    if (!map.open || map.children.length > 1) return;
    const { mountGraph } = await import("./map.js");
    const engine = await loadEngine();
    const box = el("div", { class: "graph-box", tabindex: 0, role: "region", "aria-label": "Skill map, scrolls sideways" });
    map.append(box);
    mountGraph(box, engine.graph(plan.skills));
  });
  result.replaceChildren(
    title,
    plan.steps.length > 0 && el("p", { class: "lead" },
      `${plural(learn, "course or resource", "courses and resources")}, ${plural(projects, "project")}, about ${hours(plan.total_minutes)} in total. At ${a.hours} hours a week that is ${plural(plan.total_weeks, "week")}.`),
    plan.mastered.length > 0 && el("p", {}, `Skipped because you already know them: ${plan.mastered.map((s) => g.skills[s]?.name).filter(Boolean).join(", ")}.`),
    ...plan.warnings.map((w) => el("p", { class: "notice" }, w.message)),
    buttons(),
    plan.skills.length > 1 ? map : "",
    el("ol", { class: "route" }, plan.steps.map((s) => stepNode(s, { graph: g, resources, track: false }))),
    plan.steps.length > 6 ? buttons() : "",
  );
  result.hidden = false;
  title.focus();
  title.scrollIntoView({ block: "start" });
}

function restore() {
  const saved = load().answers;
  const goals = params.getAll("goal").length ? params.getAll("goal") : saved?.goals || [];
  for (const i of $$("input[name=goal]", form)) i.checked = goals.includes(i.value);
  const [domain, level] = (params.get("subject") || "").split(":");
  if (domain && [...$("#subject").options].some((o) => o.value === domain)) {
    $("#subject").value = domain;
    if (LEVELS.includes(level)) $("#subject-level").value = level;
  }
  if (!saved) return;
  for (const name of ["experience", "access", "purpose"]) {
    const input = $(`input[name=${name}][value="${saved[name]}"]`, form);
    if (input) input.checked = true;
  }
  $("#hours").value = saved.hours;
  $("#weeks").value = saved.weeks || "";
}

form.addEventListener("submit", create);
$("#next").addEventListener("click", () => go(1));
$("#back").addEventListener("click", () => go(-1));
form.addEventListener("keydown", (e) => {
  // Enter moves on instead of submitting half a form.
  if (e.key === "Enter" && e.target.matches("input") && at < parts.length - 1) {
    e.preventDefault();
    go(1);
  }
});

try {
  g = await graph();
  restore();
  form.classList.add("guided");
  show(0, false);
  if (Object.keys(load().done).length) say("Finished steps stay finished when you rebuild your path.");
} catch (e) {
  failed(e);
}
