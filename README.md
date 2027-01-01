# Stepwise: learn AWS in the right order

A free, open-source site that answers three questions for anyone learning AWS: where should I start, what comes next and why, and what can I build to prove I understand it?

Say which field you know and how well, pick what you want next and how much time you have, and it builds an ordered path of official AWS training, with a reason for every step, projects to build, and a calendar. There is no account, tracking, paid API or server.

It links to AWS's own training. It does not copy courses, get around subscriptions or award AWS certifications. Independent project, not affiliated with AWS.

## What is in it

| | |
|---|---|
| Subjects | 45, from cloud foundations to robotics, banking and telecoms. Nine broad ones, such as security, are split into parts and can still be picked whole |
| Skills | 204, connected by prerequisites. Every one has a free resource |
| Resources | 604: 598 current and 6 retired, kept for reference |
| Projects | 169, of which 32 were made to join two fields. Each has finish conditions and a way to do it without an AWS bill |
| Subject paths | 135: beginner, intermediate and advanced for every subject |
| Goal paths | 87: 1 start, 13 roles, 9 builds, 32 moves between fields, 12 certifications, 10 microcredentials and 10 badges |

**The catalog is a selection, not all of AWS Skill Builder.** No subject can be called complete, because AWS publishes no count per subject. AWS's terms rule out crawling its training site, so records are added by hand. Many were confirmed through a search engine's copy of the course page, or through an AWS training guide, rather than on the page itself. Each record says which. See [coverage](docs/COVERAGE.md) and the [data-sourcing policy](docs/DATA_SOURCING.md).

## Run it

You need [Rust](https://rustup.rs). The right version and the WebAssembly target install themselves.

```sh
cargo site build     # writes the site to dist/
cargo site serve     # http://localhost:8080
```

## Test it

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo catalog validate      # records, links between them, cycles
cargo site size             # fails if a page passes 150 KB compressed
```

Browser tests need Node. The site itself does not.

```sh
npm install --prefix tests/browser
npx --prefix tests/browser playwright install chromium
cargo site build --base /free_aws
cargo site serve --base /free_aws    # leave running, then in a second terminal:
node tests/browser/run.mjs http://localhost:8080/free_aws
```

## Publish it

**GitHub Pages:** in the repository, open Settings > Pages and set Source to "GitHub Actions". Every push to `main` then tests, builds and publishes.

**Any other static host:** run `cargo site build --origin https://your-site.example` and upload `dist/`. If the site lives in a subfolder, add `--base /folder`. Netlify and Cloudflare Pages also apply the security headers in `dist/_headers`; GitHub Pages ignores that file.

## Maintain it

```sh
cargo catalog coverage --write        # update docs/COVERAGE.md
cargo catalog check-links             # check up to 25 documentation links, list the rest to open by hand
cargo catalog import records.toml     # add reviewed records
cargo catalog discover records.json   # sort raw records into subjects and spot new ones
```

## Find your way around

| Folder | Holds |
|---|---|
| `data/` | The catalog: subjects, skills, projects, goals and resources, as text files |
| `crates/core` | The path engine. No AI model: the same answers always give the same path |
| `crates/site`, `web/` | The page generator, and the styles and scripts |
| `crates/wasm` | The engine for the browser, loaded only to build a personal path |
| `crates/catalog` | The catalog tools |

More: [coverage report and build plan](docs/ROADMAP.md), [architecture](docs/ARCHITECTURE.md), [performance](docs/PERFORMANCE.md), [contributing](CONTRIBUTING.md), [licences](LICENSES.md).
