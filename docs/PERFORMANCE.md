# Performance

Target: under 150 KB compressed for a page's HTML, CSS and JavaScript. `cargo site size` measures it with gzip and CI fails if a page exceeds it.

Measured on 31 December 2026 with 436 resources, in KB after gzip:

| Page | HTML | CSS | JS | Total | With font |
|---|--:|--:|--:|--:|--:|
| Heaviest (project library) | 14.3 | 3.8 | 4.9 | 23.0 | 55.5 |
| Build a path | 7.4 | 3.8 | 10.7 | 21.9 | 54.3 |
| Course explorer | 4.7 | 3.8 | 8.4 | 16.9 | 49.4 |
| My learning | 1.1 | 3.8 | 9.4 | 14.3 | 46.7 |
| Home | 5.9 | 3.8 | 4.2 | 13.8 | 46.3 |

Loaded later, only when needed:

| File | Size | When |
|---|--:|---|
| Path engine (WebAssembly) | 131.6 | Building or rebuilding a path, making a calendar, drawing a personal map |
| Engine loader | 2.8 | With the engine |
| Skills, projects and goals | 51.2 | Builder, dashboard, explorer, map details |
| Resources | 69.1 in 45 files, largest 3.2 | One file per subject a path uses; the explorer loads all of them |

These are transfer sizes. Load time on real phones and networks has not been measured.
