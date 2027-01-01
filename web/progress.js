// Check marks on prebuilt paths and project criteria.
import { $$, load, save, setDone } from "./core.js";

for (const box of $$("input[data-step]")) {
  const step = JSON.parse(box.dataset.step);
  const row = box.closest(".step");
  box.checked = Boolean(load().done[step.id]);
  row?.classList.toggle("done", box.checked);
  box.addEventListener("change", () => {
    setDone(step, box.checked);
    row?.classList.toggle("done", box.checked);
  });
}
for (const list of $$("[data-criteria]")) {
  const id = list.dataset.criteria;
  const boxes = $$("input", list);
  const on = new Set(load().criteria[id] || []);
  boxes.forEach((b, i) => {
    b.checked = on.has(i);
    b.addEventListener("change", () => {
      b.checked ? on.add(i) : on.delete(i);
      save({ criteria: { ...load().criteria, [id]: [...on] } });
    });
  });
}
const filter = document.querySelector("#project-filter");
if (filter) {
  const cards = $$("[data-project]");
  const apply = () => {
    const f = Object.fromEntries(new FormData(filter));
    let n = 0;
    for (const c of cards) {
      c.hidden = Boolean((f.level && c.dataset.level !== f.level) || (f.cost && c.dataset.cost !== f.cost) || (f.domain && !c.dataset.domain.split(" ").includes(f.domain)) || (f.mixed && !("mixed" in c.dataset)));
      if (!c.hidden) n++;
    }
    for (const s of $$("[data-group]")) s.hidden = !s.querySelector("[data-project]:not([hidden])");
    document.querySelector("#project-count").textContent = `${n} of ${cards.length} projects`;
  };
  filter.addEventListener("input", apply);
  filter.addEventListener("submit", (e) => e.preventDefault());
  apply();
}
