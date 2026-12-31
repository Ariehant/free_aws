// Draws plan steps and keeps their check marks and notes in storage.
import { base, el, hours, load, plural, safeHref, save, setDone } from "./core.js";

const KIND = { learn: "Learn", check: "Check", project: "Project", gap: "Not covered", finish: "Prepare" };
export const ACCESS = { free: "Free", mixed: "Partly free", subscription: "Subscription", unverified: "Access unverified" };
/** Matches `earns` in crates/site/src/views.rs. */
export const EARNS = { certification: "Earns a certification", microcredential: "Earns a microcredential", badge: "Earns a badge" };
const COST = { local: "No AWS account needed", "low-cost": "AWS account: small charges possible", billable: "AWS account: billable" };

const badge = (kind, label) => el("span", { class: `badge ${kind}` }, label);

export function weeks(step) {
  return step.start_week === step.end_week ? `Week ${step.start_week}` : `Weeks ${step.start_week}–${step.end_week}`;
}

function heading(step, resource) {
  if (step.kind === "project") return el("a", { href: `${base}/projects/${step.item}/` }, step.title);
  const url = resource && safeHref(resource.url);
  if (url) return el("a", { href: url, rel: "noopener" }, step.title);
  if (step.kind === "gap") return el("a", { href: `${base}/skills/${step.item}/` }, step.title);
  return step.title;
}

/** ctx: { graph, resources, onchange, headingLevel, reasonsOpen } */
export function stepNode(step, ctx) {
  const resource = ctx.resources.get(step.item);
  const project = step.kind === "project" ? ctx.graph.projects[step.item] : null;
  const state = load();
  const node = el("li", { class: `step ${step.kind}`, "data-step": step.id });
  node.classList.toggle("done", Boolean(state.done[step.id]));
  const tags = [el("span", { class: "kind" }, step.kind === "finish" && resource?.awards ? "Earn it" : KIND[step.kind])];
  if (step.minutes) tags.push(el("span", {}, step.kind === "learn" && !step.minutes_published ? `about ${hours(step.minutes)} (allowance)` : hours(step.minutes)));
  if (step.kind !== "gap") tags.push(el("span", {}, weeks(step)));
  if (resource) tags.push(badge(resource.access, ACCESS[resource.access]));
  if (resource?.own_account) tags.push(badge("billable", "Uses your AWS account"));
  if (resource?.awards) tags.push(badge("award", EARNS[resource.awards]));
  if (project) tags.push(badge(project.cost, COST[project.cost]));
  const h = ctx.headingLevel || "h3";
  const body = el("div", { class: "body" }, el("p", { class: "meta" }, tags), el(h, {}, heading(step, resource)));
  if (step.kind === "check") {
    body.append(
      el("p", {}, step.reasons[0] || ""),
      el("ul", { class: "can" }, step.skills.map((s) => ctx.graph.skills[s]).filter(Boolean).map((s) => el("li", {}, `I can ${s.check}.`))),
    );
  } else {
    const [first, ...rest] = step.reasons;
    if (first) body.append(el("p", { class: "why" }, first));
    if (rest.length) body.append(el("ul", { class: "more" }, rest.map((r) => el("li", {}, r))));
    if (project) body.append(el("p", {}, project.brief));
  }
  const alt = step.alternatives.map((id) => ctx.resources.get(id)).filter((r) => r && safeHref(r.url));
  if (alt.length) {
    body.append(
      el("details", {}, el("summary", {}, step.kind === "gap" ? "What we left out" : plural(alt.length, "alternative")),
        el("ul", {}, alt.map((r) => el("li", {}, el("a", { href: r.url, rel: "noopener" }, r.title), " ", badge(r.access, ACCESS[r.access]))))),
    );
  }
  if (step.kind !== "gap" && ctx.track !== false) body.append(controls(step, node, ctx));
  node.append(body);
  return node;
}

function controls(step, node, ctx) {
  const state = load();
  const box = el("input", {
    type: "checkbox",
    onchange: () => {
      setDone(step, box.checked);
      node.classList.toggle("done", box.checked);
      ctx.onchange?.(step, box.checked);
    },
  });
  box.checked = Boolean(state.done[step.id]);
  const area = el("textarea", { rows: 3, maxlength: 5000, "aria-label": `Notes for ${step.title}` });
  area.value = state.notes[step.id] || "";
  area.addEventListener("input", () => {
    const notes = { ...load().notes };
    if (area.value) notes[step.id] = area.value;
    else delete notes[step.id];
    save({ notes });
  });
  return el("div", { class: "controls" },
    el("label", { class: "tick" }, box, " Done"),
    el("details", { open: Boolean(area.value) }, el("summary", {}, "Notes"), area));
}
