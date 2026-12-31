// Makes a prerequisite graph interactive: progress, lineage and details.
import { $, $$, base, el, graph, load, mastered, safeHref, shard } from "./core.js";
import { ACCESS } from "./steps.js";

/** Insert SVG produced by the engine, whose text is already escaped. */
export function mountGraph(box, svg, plan) {
  const doc = new DOMParser().parseFromString(svg.replace("<svg ", '<svg xmlns="http://www.w3.org/2000/svg" '), "image/svg+xml");
  if (doc.querySelector("parsererror")) throw new Error("The map data is damaged.");
  box.append(document.importNode(doc.documentElement, true));
  activate(box, plan);
}

function activate(box, plan = load().plan) {
  const have = mastered();
  plan?.mastered.forEach((s) => have.add(s));
  const state = load();
  const next = plan?.steps.find((s) => s.kind === "learn" && !state.done[s.id]);
  const nodes = $$(".node", box);
  const edges = $$(".edge", box);
  for (const n of nodes) {
    const id = n.dataset.skill;
    const status = have.has(id) ? "have" : next?.skills.includes(id) ? "now" : "todo";
    n.classList.add(status);
    const label = { have: "completed", now: "in progress", todo: "remaining" }[status];
    n.setAttribute("aria-label", `${n.getAttribute("aria-label")}, ${label}`);
  }
  const lineage = (id) => {
    const seen = new Set([id]);
    const walk = (from, to, start) => {
      const stack = [start];
      while (stack.length) {
        const x = stack.pop();
        for (const e of edges) {
          if (e.classList.contains("req") && e.dataset[from] === x && !seen.has(e.dataset[to])) {
            seen.add(e.dataset[to]);
            stack.push(e.dataset[to]);
          }
        }
      }
    };
    walk("to", "from", id);
    return seen;
  };
  const light = (id) => {
    const on = id ? lineage(id) : null;
    box.classList.toggle("focused", Boolean(on));
    nodes.forEach((n) => n.classList.toggle("lit", Boolean(on?.has(n.dataset.skill))));
    edges.forEach((e) => e.classList.toggle("lit", Boolean(on?.has(e.dataset.from) && on.has(e.dataset.to))));
  };
  const panel = el("div", { class: "panel", "aria-live": "polite" }, el("p", {}, "Choose a skill to see what it needs and where to learn it."));
  box.after(panel);
  let selected = null;
  for (const n of nodes) {
    const id = n.dataset.skill;
    n.addEventListener("pointerenter", () => light(id));
    n.addEventListener("pointerleave", () => light(selected));
    n.addEventListener("focus", () => light(id));
    n.addEventListener("blur", () => light(selected));
    n.addEventListener("click", (e) => {
      if (e.metaKey || e.ctrlKey || e.shiftKey) return;
      e.preventDefault();
      selected = id;
      light(id);
      nodes.forEach((x) => (x === n ? x.setAttribute("aria-current", "true") : x.removeAttribute("aria-current")));
      describe(panel, id);
    });
  }
}

async function describe(panel, id) {
  const page = `${base}/skills/${id}/`;
  try {
    const g = await graph();
    const s = g.skills[id];
    const list = (await shard(s.domain)).filter((r) => r.status === "active" && r.skills.includes(id));
    const names = (ids) => ids.map((x, i) => [i ? ", " : "", el("a", { href: `${base}/skills/${x}/` }, g.skills[x]?.name || x)]).flat();
    panel.replaceChildren(
      el("h3", {}, s.name),
      el("p", {}, s.summary),
      s.requires?.length ? el("p", {}, el("b", {}, "Needs first: "), names(s.requires)) : el("p", {}, "Nothing is needed first."),
      s.recommends?.length ? el("p", {}, el("b", {}, "Helpful first: "), names(s.recommends)) : "",
      s.related?.length ? el("p", {}, el("b", {}, "Related: "), names(s.related)) : "",
      el("p", {}, el("b", {}, list.length > 1 ? "Learn it with any of these:" : list.length ? "Learn it with:" : "No checked resource teaches this yet.")),
      list.length ? el("ul", {}, list.map((r) => el("li", {}, el("a", { href: safeHref(r.url), rel: "noopener" }, r.title), " ", el("span", { class: `badge ${r.access}` }, ACCESS[r.access])))) : "",
      el("p", {}, el("a", { href: page }, "Full skill page")),
    );
  } catch {
    location.href = page;
  }
}

for (const box of $$("[data-graph]")) activate(box);
$("#map-domain")?.addEventListener("change", (e) => {
  if (e.target.value) location.href = `${base}/map/${e.target.value}/`;
});
