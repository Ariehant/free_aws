# Data-sourcing policy

This catalog points learners to official training. It must never replace, copy or misdescribe it.

## What we use

Public, official sources only:

- AWS Skill Builder: <https://skillbuilder.aws/>
- AWS Ramp-Up Guides: <https://aws.amazon.com/training/ramp-up-guides/>
- AWS training by role and solution: <https://aws.amazon.com/training/learn-about/>
- AWS documentation: <https://docs.aws.amazon.com/>
- Skill Builder subscription comparison: <https://skillbuilder.aws/subscriptions>

A resource from another official publisher, such as the ROS 2 documentation, is allowed when AWS has no equivalent. Its `provider` field says who publishes it.

## What we store

Facts about a resource: title, link, type, level, duration, access, languages and services. Summaries, learning outcomes, skills, prerequisites, projects and the order of study are written by this project.

We never store course text, transcripts, slides, quiz questions, answers, or anything behind a sign-in or a subscription.

## How a record is checked

Every record has a `verified_on` date and at least one `evidence` entry that says which facts it supports. `method` says how strong the evidence is:

| Method | Meaning |
|---|---|
| `official-page` | A person or tool read the resource's own public page. |
| `official-listing` | An official AWS index, guide or announcement names it. |
| `search-index` | Only a search engine's copy of the official page was read. Weaker; replace it when you can. |

Rules the validator enforces:

- An active record needs a `verified_on` date.
- A stated price or duration needs evidence.
- AWS records must link to an AWS site over HTTPS.
- Records older than 180 days are flagged as stale.

Rules reviewers enforce:

- If a duration is unknown, leave `minutes` out. Never estimate it.
- If access is unclear, use `access = "unverified"`. The engine will not treat it as free.
- When sources disagree, use the resource's own page and record the disagreement in the evidence.
- If a resource covers only part of its skills (one product, one case or a short overview), set `narrow = true`. Paths then prefer something broader and offer this as an alternative.
- Do not mark a subject as fully indexed. The coverage report works that out, and only against a published AWS count.

## Why this catalog is not a crawl

The [AWS Site Terms](https://aws.amazon.com/terms/) say the licence to use the site does not include "any use of data mining, robots, or similar data gathering and extraction tools". A permissive robots.txt does not change that. So Skill Builder is **not** crawled, enumerated or searched by script, and this catalog is a selection rather than a copy of theirs.

Records are found in three ways instead:

| Source | Used for |
|---|---|
| A public search engine's index of Skill Builder | Current links, and the level, duration and access shown there. Recorded as `search-index`. |
| AWS's published Ramp-Up Guides, read as a reference | Titles, levels, durations, and which items AWS marks as paid. The guides are not republished. |
| `docs.aws.amazon.com`, which is openly licensed | Documentation pages, each opened once to confirm the link and title. |

Some courses appear only in a Ramp-Up Guide. They are recorded as free when the guide does not mark them as paid **and** AWS's training FAQ says self-paced digital courses are free. The evidence on each such record says that its own page was not checked.

AWS retires courses without updating its guides, so a guide alone is not enough for a new record: the search index must also show the course in the current catalog. Search for one exact title at a time. [GUIDE_TITLES.md](GUIDE_TITLES.md) lists the titles already checked and not added.

AWS's training blog announces new courses. Read it through the search index or in a browser, like the rest of `aws.amazon.com`. Do not download it with a script: the same terms apply.

Some courses are in the catalog, but the index does not show their current address. Their link opens a Skill Builder search for the exact title, `status_note` tells the learner so, and the evidence names the page where the listing was seen. Replace the link when the address is known.

Importing the full catalog would need written permission from AWS. Whoever runs this site can ask for it. `cargo catalog import` and `cargo catalog discover` accept such data if it is ever granted.

## Automated requests

`cargo catalog fetch` and `cargo catalog check-links` request only `docs.aws.amazon.com`. `check-links` requests at most 25 pages a run, oldest check first, and lists the other links for a person to open. Both tools follow robots.txt, wait at least a second between requests (two by default), honour `Crawl-delay`, cache pages for a week and send no credentials. If robots.txt cannot be read, they do not fetch the page.

`--permitted-host` adds another AWS host. Use it only if AWS has given you permission. Nothing runs on a schedule. Do not add a tool that signs in, avoids a block or raises the rate.

## Retired services

AWS lists [services that have shut down](https://docs.aws.amazon.com/general/latest/gr/full_shutdown_services.html) and [services closed to new customers](https://docs.aws.amazon.com/general/latest/gr/maintenance_services.html). Check both before adding a record. Training for a listed service is kept as `deprecated` with a note, so old links and saved progress still make sense, and the engine never recommends it.

## Corrections and removal

Open an issue to correct a record. If you represent a publisher and want a record changed or removed, say so in an issue and it will be handled first.
