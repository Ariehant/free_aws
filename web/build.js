// Guided path builder.
import { $, $$, base, el, graph, hours, load, loadEngine, mastered, members, plural, resourcesFor, save, say, toRequest } from "./core.js";
import { stepNode } from "./steps.js";

const form = $("#builder");
const parts = $$("fieldset.question", form);
const result = $("#result");
const params = new URLSearchParams(location.search);
let at = 0;
let g;

const checked = (name) => $$(`input[name=${name}]:checked`, form).map((i) => i.value);
const LEVELS = ["beginner", "intermediate", "advanced"];

const fieldName = (id) => [...g.domains, ...g.families].find((d) => d.id === id)?.name || id;

/** Skills of a "field:level" choice, up to and including that level. */
function skillsUpTo(choice) {
  const [domain, level] = choice.split(":");
  const top = LEVELS.indexOf(level);
  const parts = members(g, domain);
  return Object.values(g.skills).filter((s) => parts.includes(s.domain) && LEVELS.indexOf(s.level) <= top).map((s) => s.id);
}
const valid = (choice) => {
  const [domain, level] = choice.split(":");
  return LEVELS.includes(level) && members(g, domain).length > 0;
};

/** Chosen rows as "domain:level"; the last choice wins if a field repeats. */
function rows(box) {
  const out = new Map();
  for (const r of $$(".row", box)) {
    const domain = $("[data-part=domain]", r).value;
    if (domain) out.set(domain, `${domain}:${$("[data-part=level]", r).value}`);
  }
  return [...out.values()];
}
function addRow(box, ask, choice = "", focus = false) {
  const row = $("#row").content.firstElementChild.cloneNode(true);
  $("[data-part=ask]", row).textContent = ask;
  const [domain, level] = choice.split(":");
  $("[data-part=domain]", row).value = domain || "";
  $("[data-part=level]", row).value = level || "beginner";
  $("button", row).addEventListener("click", () => {
    row.remove();
    box.nextElementSibling.focus();
    fromField();
  });
  box.append(row);
  if (focus) $("select", row).focus();
}
const addField = (choice, focus) => addRow($("#fields"), "My level", choice || ":intermediate", focus);
const addTarget = (choice, focus) => addRow($("#targets"), "Learn up to", choice, focus);

/** Offer what follows from the fields the learner already knows. */
function fromField(chosen = checked("deeper")) {
  const known = new Map(rows($("#fields")).map((f) => f.split(":")));
  for (const x of $$("[data-deeper]", form)) x.remove();
  for (const [domain, level] of known) {
    for (const up of LEVELS.slice(LEVELS.indexOf(level) + 1)) {
      const value = `${domain}:${up}`;
      const input = el("input", { type: "checkbox", name: "deeper", value });
      input.checked = chosen.includes(value);
      $("#deeper").before(el("label", { class: "choice", "data-deeper": true }, input,
        el("span", {}, el("b", {}, `Go deeper in ${fieldName(domain)}`), el("small", {}, `Up to ${up} level.`))));
    }
  }
  const parts = new Set([...known.keys()].flatMap((id) => members(g, id)));
  for (const x of $$("[data-from]", form)) {
    const input = $("input", x);
    // A chosen move stays visible even if its field is not listed.
    x.hidden = !members(g, x.dataset.from).some((d) => parts.has(d)) && !input.checked;
  }
  $("#from-field").hidden = !$("#from-field .choice:not([hidden])");
}

function answers() {
  const goals = checked("goal");
  const fields = rows($("#fields"));
  const deeper = checked("deeper");
  const targets = rows($("#targets"));
  const wanted = [...new Set([...deeper, ...targets])];
  const names = goals.map((id) => g.goals.find((x) => x.id === id)?.name).filter(Boolean);
  for (const w of wanted) names.push(`${fieldName(w.split(":")[0])} (${w.split(":")[1]})`);
  return {
    goals,
    fields,
    deeper,
    targets,
    skills: [...new Set(wanted.flatMap(skillsUpTo))],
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
  if (index === 1 && !a.goals.length && !a.skills.length) return "Choose at least one field or goal.";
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
  return (s) => s.level === "beginner" && ["foundations", "compute", "storage", "networking", "identity-access", "data-compliance", "cloud-operations", "cost"].includes(s.domain) || s.id === "aws-cli-sdk";
}

let askedFor = "";
async function askSkills() {
  const a = answers();
  const key = JSON.stringify([a.goals, a.skills, a.experience, a.fields]);
  if (key === askedFor) return;
  const box = $("#known");
  box.replaceChildren(el("p", {}, "Working out what this goal needs…"));
  const engine = await loadEngine();
  const field = new Set(a.fields.flatMap(skillsUpTo));
  // Someone who has never used AWS gets credit only for what needs no AWS.
  const fromWork = [...field].filter((id) => a.experience !== "none" || g.skills[id].without_aws);
  const needed = engine.needed({ goals: a.goals, skills: a.skills, minutes_per_week: 60 });
  const ids = [...new Set([...needed, ...field])];
  const have = mastered();
  const guess = presumed(a.experience);
  const groups = new Map();
  for (const id of ids) {
    const s = g.skills[id];
    if (!groups.has(s.domain)) groups.set(s.domain, []);
    groups.get(s.domain).push(s);
  }
  const held = field.size - fromWork.length;
  box.replaceChildren(
    field.size > 0 && el("p", { class: "notice" }, held
      ? "You have not used AWS, so only the skills in your field that need no AWS are ticked. The AWS basics stay in your path until you tick them."
      : "Ticked from the field and level you gave. Untick anything you could not do today."),
    ...[...groups].map(([domain, list]) =>
      el("fieldset", { class: "group" },
        el("legend", {}, g.domains.find((d) => d.id === domain)?.name || domain),
        list.map((s) => {
          const input = el("input", { type: "checkbox", name: "known", value: s.id });
          input.checked = have.has(s.id) || guess(s) || fromWork.includes(s.id);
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
  if (at === 0 && step > 0) fromField();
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
  const bad = [1, 3].find((i) => problem(i));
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
    // Unticked basics stay in the path even when a ticked skill builds on them.
    if (a.experience === "none" && a.fields.length) {
      a.lacking = Object.values(g.skills).filter((s) => s.domain === "foundations" && !known.includes(s.id)).map((s) => s.id);
    }
    const plan = await engine.plan(toRequest(a, { ...load(), known }));
    await draw(plan, a, known);
  } catch (e) {
    failed(e);
  } finally {
    button.disabled = false;
  }
}

/** Say so when no project in the plan joins the old field and the new one. */
function unjoined(a, plan) {
  const from = a.fields.map((f) => f.split(":")[0]);
  const into = a.targets.map((f) => f.split(":")[0]).filter((id) => !from.some((f) => members(g, f).some((d) => members(g, id).includes(d))));
  if (!from.length || !into.length || !plan.steps.length) return "";
  const joined = plan.steps.filter((s) => s.kind === "project").some((s) => {
    const fields = new Set(g.projects[s.item]?.skills.map((k) => g.skills[k]?.domain));
    const uses = (list) => list.some((id) => members(g, id).some((d) => fields.has(d)));
    return uses(from) && uses(into);
  });
  if (joined) return "";
  const list = (ids) => ids.map(fieldName).join(" and ");
  return `No project in this path joins ${list(from)} with ${list(into)}. Try to use your own field in the projects below.`;
}

async function draw(plan, a, known) {
  const resources = await resourcesFor(plan);
  const learn = plan.steps.filter((s) => s.kind === "learn").length;
  const projects = plan.steps.filter((s) => s.kind === "project").length;
  const missing = unjoined(a, plan);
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
    missing && el("p", { class: "notice" }, missing),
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
  const goals = params.has("goal") || params.has("subject") ? params.getAll("goal") : saved?.goals || [];
  for (const i of $$("input[name=goal]", form)) {
    i.checked = goals.includes(i.value);
    if (i.checked) i.closest("details")?.setAttribute("open", "");
  }
  // An address that names a goal or subject replaces the saved choice.
  const linked = params.has("goal") || params.has("subject");
  const from = params.getAll("from").filter(valid);
  for (const f of from.length ? from : (saved?.fields || []).filter(valid)) addField(f);
  for (const t of linked ? params.getAll("subject").filter(valid) : (saved?.targets || []).filter(valid)) addTarget(t);
  if (!$("#fields .row")) addField();
  if (!$("#targets .row")) addTarget("");
  fromField(linked ? [] : saved?.deeper);
  if (!saved) return;
  for (const name of ["experience", "access", "purpose"]) {
    const input = $(`input[name=${name}][value="${saved[name]}"]`, form);
    if (input) input.checked = true;
  }
  $("#hours").value = saved.hours;
  $("#weeks").value = saved.weeks || "";
}

form.addEventListener("submit", create);
$("#add-field").addEventListener("click", () => addField("", true));
$("#add-target").addEventListener("click", () => addTarget("", true));
$("#next").addEventListener("click", () => go(1));
$("#back").addEventListener("click", () => go(-1));
form.addEventListener("keydown", (e) => {
  // Enter moves on instead of submitting half a form.
  if (e.key === "Enter" && e.target.matches("input, select") && at < parts.length - 1) {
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
