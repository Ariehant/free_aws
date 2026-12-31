# Performance

Target: under 150 KB compressed for a page's HTML, CSS and JavaScript. `cargo site size` measures it with gzip and CI fails if a page exceeds it.

Measured on 31 December 2026 with 283 resources, in KB after gzip:

| Page | HTML | CSS | JS | Total | With font |
|---|--:|--:|--:|--:|--:|
| Heaviest (Solutions Architect – Professional path) | 12.9 | 3.8 | 4.8 | 21.5 | 54.0 |
| Build a path | 6.6 | 3.8 | 10.5 | 20.9 | 53.3 |
| Project library | 10.0 | 3.8 | 4.8 | 18.6 | 51.1 |
| Course explorer | 4.0 | 3.8 | 8.3 | 16.1 | 48.6 |
| My learning | 1.1 | 3.8 | 9.3 | 14.2 | 46.7 |
| Home | 5.4 | 3.8 | 4.1 | 13.3 | 45.8 |

Loaded later, only when needed:

| File | Size | When |
|---|--:|---|
| Path engine (WebAssembly) | 130.6 | Building or rebuilding a path, making a calendar, drawing a personal map |
| Engine loader | 2.8 | With the engine |
| Skills, projects and goals | 37.3 | Builder, dashboard, explorer, map details |
| Resources | 48.6 in 29 files, largest 3.6 | One file per subject a path uses; the explorer loads all of them |

These are transfer sizes. Load time on real phones and networks has not been measured.
