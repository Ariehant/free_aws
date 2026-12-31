# Performance

Target: under 150 KB compressed for a page's HTML, CSS and JavaScript. `cargo site size` measures it with gzip and CI fails if a page exceeds it.

Measured on 31 December 2026 with 265 resources, in KB after gzip:

| Page | HTML | CSS | JS | Total | With font |
|---|--:|--:|--:|--:|--:|
| Heaviest (Solutions Architect certification path) | 9.5 | 3.6 | 4.7 | 17.8 | 50.3 |
| Build a path | 4.1 | 3.6 | 8.8 | 16.6 | 49.0 |
| Course explorer | 3.2 | 3.6 | 8.1 | 14.9 | 47.4 |
| My learning | 1.1 | 3.6 | 9.1 | 13.8 | 46.3 |
| Home | 4.2 | 3.6 | 4.0 | 11.9 | 44.4 |

Loaded later, only when needed:

| File | Size | When |
|---|--:|---|
| Path engine (WebAssembly) | 119.8 | Building or rebuilding a path, making a calendar, drawing a personal map |
| Engine loader | 2.8 | With the engine |
| Skills and projects | 29.8 | Builder, dashboard, explorer, map details |
| Resources | 45.2 in 29 files, largest 2.9 | One file per subject a path uses; the explorer loads all of them |

These are transfer sizes. Load time on real phones and networks has not been measured.
