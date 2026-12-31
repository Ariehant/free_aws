// End-to-end checks against a running site: node run.mjs http://localhost:8080/free_aws
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
const { chromium } = createRequire(import.meta.url)("playwright");

const base = process.argv[2].replace(/\/$/, "");
const browser = await chromium.launch();
const failures = [];
const queue = [];
const test = (...args) => queue.push(args);

async function runTest(name, run, options = {}) {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, acceptDownloads: true, ...options });
  const page = await context.newPage();
  page.setDefaultTimeout(15_000);
  const problems = [];
  page.on("pageerror", (e) => problems.push(String(e)));
  page.on("console", (m) => m.type() === "error" && !options.allowErrors && problems.push(m.text()));
  page.on("request", (r) => /^https?:/.test(r.url()) && !r.url().startsWith(new URL(base).origin) && problems.push(`third-party request: ${r.url()}`));
  try {
    await run(page, context);
    assert.deepEqual(problems, []);
    console.log(`ok   ${name}`);
  } catch (e) {
    failures.push(name);
    console.log(`FAIL ${name}\n     ${String(e.message).split("\n").slice(0, 6).join("\n     ")}`);
  }
  await context.close();
}

/** Fill the last row of a "field and level" list. */
async function pick(page, list, choice) {
  const [domain, level] = choice.split(":");
  await page.click(list === "fields" ? "#add-field" : "#add-target");
  const row = page.locator(`#${list} .row`).last();
  await row.locator("[data-part=domain]").selectOption(domain);
  await row.locator("[data-part=level]").selectOption(level);
}

async function answer(page, { goals = [], fields = [], targets = [], deeper = [], experience = "none", hours = "5", access = "free-only", purpose = "projects", weeks }) {
  await page.goto(`${base}/build/`);
  await page.check(`input[name=experience][value=${experience}]`);
  for (const f of fields) await pick(page, "fields", f);
  await page.click("#next");
  for (const t of targets) await pick(page, "targets", t);
  for (const d of deeper) await page.check(`input[name=deeper][value="${d}"]`);
  for (const g of goals) {
    // Goals sit in folded groups; open the one that holds this goal.
    await page.$eval(`input[value="${g}"]`, (i) => i.closest("details")?.setAttribute("open", ""));
    await page.check(`input[value="${g}"]`);
  }
  await page.click("#next");
  await page.waitForSelector("#known input");
  const known = await page.$$eval("#known input:checked", (x) => x.map((i) => i.value));
  await page.click("#next");
  await page.fill("#hours", hours);
  if (weeks) await page.fill("#weeks", weeks);
  await page.click("#next");
  await page.check(`input[name=access][value=${access}]`);
  await page.click("#next");
  await page.check(`input[name=purpose][value=${purpose}]`);
  await page.click("#create");
  await page.waitForSelector("#result h2");
  return known;
}
const steps = (page) => page.$$eval("#result .step", (x) => x.map((s) => s.dataset.step));

test("beginner builds, saves and resumes a path", async (page) => {
  assert.deepEqual(await answer(page, { goals: ["start-from-zero"] }), []);
  const ids = await steps(page);
  assert.ok(ids.some((s) => s.startsWith("learn:")) && ids.some((s) => s.startsWith("project:")));
  await page.click("text=Save and start this path");
  await page.waitForSelector(".next h3");
  const first = await page.textContent(".next h3");
  await page.click(".next input[type=checkbox]");
  await page.waitForFunction((t) => document.querySelector(".next h3").textContent !== t, first);
  await page.reload();
  await page.waitForSelector(".next h3");
  assert.notEqual(await page.textContent(".next h3"), first);
  assert.match(await page.textContent(".overall"), /^1 of /);
});

test("experienced engineer skips the basics", async (page) => {
  const known = await answer(page, { goals: ["solutions-architect"], experience: "work" });
  assert.ok(known.includes("cloud-concepts"));
  const work = (await steps(page)).length;
  assert.match(await page.textContent("#result"), /Skipped because you already know them/);
  await answer(page, { goals: ["solutions-architect"] });
  assert.ok((await steps(page)).length > work);
});

test("free-only never shows paid steps", async (page) => {
  await answer(page, { goals: ["robotics-engineer"] });
  assert.equal(await page.locator("#result .step.learn .meta .badge:is(.subscription,.unverified,.mixed)").count(), 0);
});

test("mixed goals and an impossible deadline", async (page) => {
  await answer(page, { goals: ["data-engineer", "build-website"], weeks: "1" });
  assert.match(await page.textContent("#result h2"), / \+ /);
  assert.match(await page.textContent("#result"), /longer than the 1 you allowed/);
  const ids = await steps(page);
  assert.equal(new Set(ids).size, ids.length);
});

test("rebuild keeps finished work; export, import, delete", async (page) => {
  await answer(page, { goals: ["build-serverless-api"] });
  await page.click("text=Save and start this path");
  await page.waitForSelector(".next h3");
  const done = await page.textContent(".next h3");
  await page.click(".next input[type=checkbox]");
  await page.click("text=Rebuild from what I know now");
  await page.waitForSelector("text=Finished earlier");
  assert.ok((await page.textContent("#dashboard")).includes(done));
  const [file] = await Promise.all([page.waitForEvent("download"), page.click("text=Export progress")]);
  const path = await file.path();
  const saved = JSON.parse(await readFile(path, "utf8"));
  assert.equal(Object.keys(saved.done).length, 1);
  page.on("dialog", (d) => d.accept());
  await page.click("text=Delete everything");
  await page.waitForSelector("text=You have not saved a path yet");
  await page.setInputFiles("#import", path);
  await page.waitForSelector(".next h3");
  // Hostile and malformed files must not break the page or add markup.
  saved.plan.steps[0].title = "<img src=x onerror=alert(1)>";
  saved.plan.steps[1].kind = "evil";
  await page.setInputFiles("#import", { name: "x.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(saved)) });
  await page.waitForSelector("text=Progress imported");
  assert.equal(await page.locator("#dashboard img").count(), 0);
  await page.setInputFiles("#import", { name: "x.json", mimeType: "application/json", buffer: Buffer.from("{") });
  await page.waitForSelector("text=not valid JSON");
});

test("moving fields brings a project that joins both", async (page) => {
  const known = await answer(page, { experience: "work", fields: ["security:intermediate"], goals: ["from-security-into-generative-ai"] });
  assert.ok(known.includes("iam-policies"));
  assert.ok((await steps(page)).includes("project:attack-your-assistant"));
  assert.match(await page.textContent("#result"), /Mixes fields: /);
});

test("only moves from the chosen field are offered", async (page) => {
  await page.goto(`${base}/build/`);
  await pick(page, "fields", "robotics:intermediate");
  await page.click("#next");
  assert.ok(await page.isVisible('input[value="from-robotics-into-machine-learning"]'));
  assert.ok(await page.isVisible('input[name=deeper][value="robotics:advanced"]'));
  assert.ok(!(await page.isVisible('input[value="from-security-into-devops"]')));
  await page.click("#next");
  assert.match(await page.textContent("#problem"), /Choose at least one/);
});

test("one part of a broad field is offered the moves of the whole field", async (page) => {
  await page.goto(`${base}/build/`);
  await pick(page, "fields", "identity-access:intermediate");
  await page.click("#next");
  assert.ok(await page.isVisible('input[value="from-security-into-devops"]'));
  assert.ok(!(await page.isVisible('input[value="from-iot-into-manufacturing"]')));
});

test("a broad field can be learned and searched as one", async (page) => {
  await answer(page, { targets: ["security:beginner"] });
  assert.match(await page.textContent("#result h2"), /Security \(beginner\)/);
  const seen = await steps(page);
  assert.ok(seen.some((s) => s.startsWith("project:")), "no project");
  await page.goto(`${base}/explore/?domain=security`);
  await page.waitForSelector("#results .card");
  const all = parseInt(await page.textContent("#count"), 10);
  await page.selectOption("#domain", "threat-response");
  await page.waitForFunction((n) => parseInt(document.querySelector("#count").textContent, 10) < n, all);
  await page.goto(`${base}/projects/`);
  await page.selectOption("#pd", "security");
  await page.waitForSelector('[data-project][data-domain*="data-compliance"]:not([hidden])');
});

test("going deeper skips the level already reached", async (page) => {
  await answer(page, { experience: "work", fields: ["containers:beginner"], deeper: ["containers:advanced"] });
  const text = await page.textContent("#result");
  assert.match(text, /Go deeper|Containers/);
  assert.ok(!(await steps(page)).includes("gap:container-basics"));
  assert.match(text, /Skipped because you already know them/);
});

test("several new fields, and honesty when no project joins them", async (page) => {
  await answer(page, { experience: "work", fields: ["quantum:beginner"], targets: ["media:beginner", "cost:beginner"] });
  assert.match(await page.textContent("#result h2"), /Media.* \+ .*beginner/i);
  assert.match(await page.textContent("#result"), /No project in this path joins/);
});

test("a field expert new to AWS keeps the AWS basics", async (page) => {
  const known = await answer(page, { fields: ["machine-learning:advanced"], targets: ["generative-ai:beginner"] });
  assert.ok(known.includes("ml-concepts") && !known.includes("sagemaker-basics"));
});

test("a badge path ends with the badge, and answers come back", async (page) => {
  await answer(page, { goals: ["badge-eks"], fields: ["devops:beginner"], targets: ["games:beginner"] });
  await page.waitForSelector("#result .step.finish >> text=Earn it");
  await page.click("text=Save and start this path");
  await page.waitForSelector(".next h3");
  await page.goto(`${base}/build/`);
  assert.equal(await page.inputValue("#fields [data-part=domain]"), "devops");
  assert.equal(await page.inputValue("#targets [data-part=domain]"), "games");
  assert.ok(await page.isChecked('input[value="badge-eks"]'));
  // An address with a choice replaces the saved one.
  await page.goto(`${base}/build/?subject=iot:advanced&from=security:intermediate`);
  assert.equal(await page.inputValue("#targets [data-part=domain]"), "iot");
  assert.equal(await page.inputValue("#fields [data-part=domain]"), "security");
  assert.ok(!(await page.isChecked('input[value="badge-eks"]')));
});

test("an award step appears even when every skill is known", async (page) => {
  await page.goto(`${base}/build/?goal=prove-agent-databases`);
  await page.click("#next");
  await page.click("#next");
  await page.waitForSelector("#known input");
  for (const i of await page.locator("#known input").all()) await i.check();
  for (let i = 0; i < 3; i++) await page.click("#next");
  await page.click("#create");
  await page.waitForSelector("#result .step.finish h3 a");
});

test("project library shows only mixed projects on request", async (page) => {
  await page.goto(`${base}/projects/`);
  await page.check("input[name=mixed]");
  await page.selectOption("#pd", "robotics");
  const titles = await page.locator("[data-project]:visible h3").allTextContents();
  assert.ok(titles.length >= 2 && titles.some((t) => /vision model/.test(t)));
});

test("explorer finds what earns a microcredential", async (page) => {
  await page.goto(`${base}/explore/?earns=microcredential`);
  await page.waitForFunction(() => /^10 results/.test(document.querySelector("#count").textContent));
  assert.equal(await page.locator("#results .badge.award").count(), 10);
});

test("calendar download", async (page) => {
  await answer(page, { goals: ["start-from-zero"] });
  await page.click("text=Save and start this path");
  await page.waitForSelector("#calendar form");
  const [file] = await Promise.all([page.waitForEvent("download"), page.click("text=Download calendar")]);
  const text = await readFile(await file.path(), "utf8");
  assert.ok(text.startsWith("BEGIN:VCALENDAR") && text.includes("BEGIN:VEVENT") && text.includes("https://"));
});

test("explorer filters and shares by address", async (page) => {
  await page.goto(`${base}/explore/`);
  await page.waitForSelector("#results .card");
  const all = Number.parseInt(await page.textContent("#count"));
  await page.selectOption("#access", "free");
  await page.fill("#q", "lambda");
  await page.waitForFunction((n) => Number.parseInt(document.querySelector("#count").textContent) < n, all);
  assert.ok(page.url().includes("access=free") && page.url().includes("q=lambda"));
  assert.equal(await page.locator("#results .badge:is(.subscription,.unverified,.mixed)").count(), 0);
  await page.fill("#q", "zzzzzz");
  await page.waitForSelector("text=Nothing matches");
});

test("map explains a skill with the keyboard", async (page) => {
  await page.goto(`${base}/map/robotics/`);
  await page.focus('.node[data-skill="ros2-basics"]');
  await page.keyboard.press("Enter");
  await page.waitForSelector(".panel h3");
  assert.match(await page.textContent(".panel"), /Needs first/);
  assert.ok((await page.locator(".node.lit").count()) >= 2);
});

test("theme choice is remembered", async (page) => {
  await page.goto(`${base}/`);
  await page.click("#theme");
  const theme = await page.evaluate(() => document.documentElement.dataset.theme);
  await page.reload();
  assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), theme);
});

test("no horizontal overflow on a phone", async (page) => {
  for (const p of ["", "build/", "paths/", "paths/solutions-architect/", "paths/certify-security/", "paths/from-security-into-generative-ai/", "paths/badge-eks/", "projects/attack-your-assistant/", "map/", "map/threat-response/", "paths/from-hpc-research-into-life-sciences/", "explore/", "subjects/robotics/", "skills/iam-basics/", "projects/", "projects/first-server/", "my/", "coverage/", "about/"]) {
    await page.goto(`${base}/${p}`);
    const over = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
    assert.ok(over <= 0, `${p || "home"} overflows by ${over}px`);
  }
});

test("works without JavaScript", async (page) => {
  await page.goto(`${base}/`);
  await page.click("text=Start from zero");
  assert.ok((await page.locator(".step.learn h3 a").count()) > 0);
  await page.goto(`${base}/build/`);
  assert.ok(await page.isVisible("text=prebuilt paths for every goal and subject"));
  await page.goto(`${base}/subjects/identity-access/`);
  assert.ok((await page.locator(".card h3 a").count()) > 0);
}, { javaScriptEnabled: false });

test("WebAssembly failure points to the prebuilt path", async (page) => {
  await page.route("**/*.wasm", (r) => r.abort());
  await page.goto(`${base}/build/`);
  await page.click("#next");
  await page.check('input[value="start-from-zero"]');
  await page.click("#next");
  await page.waitForSelector("#result a[href*='/paths/start-from-zero/']");
}, { allowErrors: true });

// Each test has its own context, so a few can run at once.
await Promise.all(Array.from({ length: 3 }, async () => {
  while (queue.length) await runTest(...queue.shift());
}));
await browser.close();
if (failures.length) {
  console.log(`\n${failures.length} failed`);
  process.exit(1);
}
