# Coverage report and build plan

Written 31 December 2026. Our own counts come from the files in `data/`. AWS counts come from AWS pages and carry a link. The plan is a proposal: none of the new fields or paths below exist yet.

## 1. Where the catalog stands

| | Now | Proposed | To build |
|---|--:|--:|--:|
| Fields | 29 | 46 | 17 |
| Field paths (beginner, intermediate, advanced) | 87 | 138 | 51 |
| Role paths | 13 | 15 | 2 |
| Certification paths | 4 | 12 | 8 |
| Microcredential paths | 0 | 10 | 10 |
| Field-to-field paths with a mixed project | 0 | 24 | 24 |
| Start and build-something paths | 10 | 10 | 0 |
| **All paths** | **114** | **209** | **95** |

Resources: 259 current, of which about 100 are on Skill Builder. AWS's training FAQ says [600+ free digital courses](https://aws.amazon.com/training/faqs/), and other AWS pages give other numbers. AWS's 39 Ramp-Up Guides name roughly 500 different Skill Builder items, about a quarter of them marked as paid. About 60 of ours are among them.

## 2. Fields that were merged

| Today, one field | Proposed fields |
|---|---|
| Generative AI | Generative AI applications; AI agents |
| Machine learning | Ready-made AI services; ML engineering and MLOps |
| Data engineering and analytics | Data engineering; Analytics and dashboards |
| Security, identity and compliance | Identity and access; Threat detection and incident response; Data protection and compliance |
| Operations and governance | Cloud operations and monitoring; Governance |
| Migration and modernisation | Migration; Application modernisation |
| Enterprise workloads | Microsoft on AWS; SAP on AWS; VMware on AWS |
| Healthcare and life sciences | Healthcare; Life sciences and genomics |
| Satellite and geospatial | Maps and geospatial; Satellite |

## 3. Fields that are missing

Financial services, manufacturing, telecommunications, public sector and non-profits, advertising and marketing, blockchain. AWS publishes a Ramp-Up Guide for [the first four](https://aws.amazon.com/training/ramp-up-guides/), a [knowledge badge for video advertising](https://aws.amazon.com/blogs/media/announcing-ai-powered-video-advertising-operations-knowledge-badge-on-aws-skill-builder/), and lists [blockchain as a service category](https://docs.aws.amazon.com/whitepapers/latest/aws-overview/amazon-web-services-cloud-platform.html).

A new field is added only if at least three skills can each be taught by a checked resource. Otherwise it stays a topic inside another field.

## 4. Credentials

**Certifications.** AWS lists [13](https://docs.aws.amazon.com/aws-certification/latest/examguides/aws-certification-exam-guides.html). Advanced Networking – Specialty [closed on 31 December 2026](https://aws.amazon.com/certification/certified-advanced-networking-specialty/), so 12 remain.

- Built: Cloud Practitioner, AI Practitioner, Solutions Architect – Associate, Developer – Associate.
- To build: AI Business Strategist, CloudOps Engineer, Data Engineer, Machine Learning Engineer, Solutions Architect – Professional, DevOps Engineer – Professional, Generative AI Developer – Professional, Security – Specialty.

**Microcredentials.** Hands-on AWS assessments, [free since 2026](https://aws.amazon.com/blogs/training-and-certification/microcredentials-from-aws-are-now-free-heres-why-that-matters/). AWS names ten. None has a path yet.

- Listed as resources: Agentic AI, Data Streaming, Databases for Agentic AI, Incident Response, MLOps.
- Not in the catalog: Serverless, Application Networking, Data Lakehouse, Data Visualization, Securing Agent Identities.

**Badges.** [Knowledge badges](https://aws.amazon.com/training/badges/) need 80% in the assessment of their learning plan. AWS publishes no full list that we found. [SimuLearn plans](https://aws.amazon.com/blogs/training-and-certification/introducing-aws-simulearn-learning-plan-badges-verifiable-proof-of-hands-on-cloud-skills/) also give badges: 12 plans, 2 of them free.

## 5. Moving between fields

The engine can already plan all 812 moves from one field to another. It leaves out what the learner knows, and none of the 812 has a gap. For example, someone who knows the whole DevOps field needs 45 hours for the whole security field, instead of 65.

What is missing is the mixing. All 87 projects stay inside one field, so nobody is asked to combine two. Proposed first 24, each with one project that needs both fields:

| From | Into |
|---|---|
| Security | AI agents, machine learning, DevOps, data engineering |
| Machine learning | Generative AI, robotics, healthcare, data engineering |
| Data engineering | Machine learning, generative AI, financial services, IoT |
| DevOps | Security, MLOps, containers, cost |
| Development | Generative AI, serverless, games, security |
| Robotics and IoT | Machine learning, AI agents, manufacturing, security |

## 6. How to build it

1. **Entry questions.** Ask "What is your field now?", "At what level?" and "Go deeper, or move into another field?". Allow several target fields.
2. **Credentials.** Add certification, microcredential and badge as a record type, and as a filter and a goal.
3. **Split the merged fields** and add the missing ones. Existing skill ids stay, so saved progress survives.
4. **Field-to-field paths.** Add the 24 mixed projects, then let the engine suggest the nearest fields to anyone who finishes a path.
5. **Fill the thin levels**, starting with the nine that have a single resource: foundations, quantum, end-user computing, media and games (advanced), and data engineering, geospatial, games and HPC (beginner).
6. **Keep it current** from AWS's monthly training announcements.

Order: 2, 1, 4, 3, 5, 6. Credentials and mixed projects add most for the least work.

## 7. What "index everything" needs

AWS's [site terms](https://aws.amazon.com/terms/) rule out collecting its catalog by robot, and copying the guides wholesale raises the same question. So full coverage needs AWS's written permission or a data feed. Until then the catalog grows by hand, path by path, and [COVERAGE.md](COVERAGE.md) says what is missing.
