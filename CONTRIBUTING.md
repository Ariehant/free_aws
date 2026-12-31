# Contributing

The most useful contribution is a checked resource record. You do not need to know Rust for that.

## Add or fix a resource

1. Open the resource's official page in your browser and read what it says about cost, level and duration. Do not script this: AWS's site terms rule out robots.
2. Add or edit a record in `data/resources/`. The file it sits in does not matter to the site; use the subject of its main skill.
3. Run `cargo catalog validate`.

```toml
[[resource]]
id = "example-course"                  # permanent: progress is stored against it
title = "Exact title from the page"
url = "https://skillbuilder.aws/..."
kind = "course"                        # course, lab, workshop, learning-plan, game, assessment, documentation
level = "beginner"                     # beginner, intermediate, advanced
minutes = 90                           # leave out if the page does not say
access = "free"                        # free, mixed, subscription, unverified
own_account = false                    # true if learners create resources in their own AWS account
services = ["Amazon S3"]
skills = ["s3-basics"]                 # ids from data/domains, most important first
prerequisites = ["aws-core-services"]
outcomes = ["Written in your own words"]
verified_on = "2026-01-31"
status = "active"

[[resource.evidence]]
url = "https://skillbuilder.aws/..."
method = "official-page"
supports = "title, level, duration, access"
```

Read the [data-sourcing policy](docs/DATA_SOURCING.md) first. Records that copy course content or guess facts will be declined.

## Retire a resource

Do not delete it. Set `status = "deprecated"`, add a `status_note`, and set `replaced_by` if there is a successor.

## Change skills, projects or paths

Edit `data/domains/<subject>.toml` or a file in `data/goals/`: `paths.toml` (roles and builds), `moves.toml` (field to field, with their projects) or `credentials.toml`. Say in the pull request why a prerequisite is required rather than recommended: `requires` puts it in every learner's path.

A move needs a project that uses skills from both fields. A credential needs its official page, the date you checked it, and a `not_covered` entry for anything the path leaves out. Copy an exam's section names and weights from AWS's guide, but nothing else.

Every project needs objective finish conditions and a `free_option` that really costs nothing.

## Change code

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo catalog validate
cargo catalog coverage --write
cargo site build && cargo site size
```

Keep `core` free of I/O and clocks. Keep the website free of third-party requests, inline scripts and frameworks. Add a test for engine changes.

By contributing you agree that your work is released under the MIT licence.
