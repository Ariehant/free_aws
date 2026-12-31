# Architecture

```
data/*.toml ──► store ──► core (validate, plan, coverage, layout) ──► site ──► dist/ (static files)
                              │
                              └──► wasm ──► browser: personal plans, calendar, personal map
```

| Crate | Job |
|---|---|
| `core` | Records, validation, prerequisite graph, path engine, classification, coverage, calendar, map drawing. No I/O, clock or randomness. |
| `store` | Reads and writes the TOML catalog. |
| `wasm` | Exposes `core` to the browser as JSON in, JSON out. |
| `catalog` | Command line: validate, measure, classify, fetch metadata, import, check links. |
| `site` | Renders pages with Askama, compiles the engine, checks internal links, measures size, previews. |

`web/` holds the CSS and plain JavaScript modules. Each page loads one module. There is no bundler.

## The path engine

`core/src/engine.rs`, in order:

1. **Targets.** Union of the skills of the chosen goals and subjects, plus the skills of any project a goal requires.
2. **Known skills.** Knowing a skill implies its prerequisites, so the known set is expanded first. `lacking` lists exceptions: someone can know machine learning and still need the AWS basics.
3. **Closure.** Everything the targets require, minus what is known. A cycle is an error that names its path.
4. **Order.** Topological. Ties go to easier skills, then skills whose recommended background is already placed, then the subject in progress.
5. **Resources.** For each skill not yet covered, usable resources are scored on how many needed skills they teach at that point, focus, access, level, time per skill, verification and fit to the learner's purpose. A resource is credited only with skills whose prerequisites are met by then. Ties go to the id. When the learner already knows something, the resources a newcomer would get are tried as well, without the known parts, and the shorter result is kept, so knowing more never means studying longer.
6. **Gaps.** If nothing fits, the skill stays in the plan as a gap with the reason: no free resource, access not confirmed, or nothing in the catalog.
7. **Projects and checks.** A project is placed after the last step that teaches something it uses, and only if the plan or the learner covers all of it. Projects a goal names are always included. For other plans, one project that joins a field the learner knows with one they are learning comes first. Self-checks come before projects and after at most about six skills.
8. **Schedule.** Steps fill the weekly budget. If a deadline cannot be met, the warning says how many hours a week would be needed.

An unknown duration uses a fixed allowance for the resource type (`Kind::assumed_minutes`). It is shown as an allowance and totalled separately.

## Extending the taxonomy

- **New domain:** add `data/domains/<id>.toml` with its skills and three projects. Pages, paths, map, filters and coverage follow. No code changes.
- **Splitting a domain:** put the old id in `data/families.toml`, set `family = "<old id>"` on each part and leave skill ids alone. A family id is accepted wherever a person or a move names a field, and means all its parts, so saved answers, links and moves keep working.
- **New skill:** add it to a domain file. Subject paths include it automatically; goals include it when something they target requires it.
- **New goal, move or credential:** add it to a file in `data/goals/`. The validator checks that a move's project uses both fields, that exam weights add up to 100, that a path teaches every skill it claims for an exam, and that a badge or microcredential path ends with the thing that awards it.
- **New resource:** add it to any file in `data/resources/`. The subjects it appears in come from its skills, so a cross-domain course is stored once.
- **Emerging topics:** `cargo catalog discover records.json` classifies raw records using each domain's `aws_categories` and `keywords`, and lists topics that no domain claims. A person decides whether they become a domain.

## Progress data

Stored under `stepwise.v1` in localStorage. Step ids are derived from resource and project ids, so progress survives rebuilding a path. Imported files are rebuilt field by field in `sanitize` (`web/core.js`), and text is only ever inserted as text.

## Security

Pages carry a Content Security Policy that allows only same-origin files, with no inline code. `wasm-unsafe-eval` is there because browsers require it to compile WebAssembly. `frame-ancestors` and `nosniff` cannot be set from HTML; the generated `_headers` file sets them on Netlify and Cloudflare Pages. **GitHub Pages ignores that file**, so those two protections are absent there.
