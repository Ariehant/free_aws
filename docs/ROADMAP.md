# Coverage report and build plan

Written 31 December 2026. Our own counts come from the files in `data/`. AWS counts come from AWS pages and carry a link. Steps 1 to 3 of section 6 were built the same day; the rest is a proposal.

## 1. Where the catalog stands

| | Now | Proposed | To build |
|---|--:|--:|--:|
| Fields | 29 | 46 | 17 |
| Field paths (beginner, intermediate, advanced) | 87 | 138 | 51 |
| Role paths | 13 | 15 | 2 |
| Certification paths | 12 | 12 | 0 |
| Microcredential paths | 10 | 10 | 0 |
| Badge paths | 9 | 9 | 0, until AWS publishes a full list |
| Field-to-field paths with a mixed project | 24 | 24 | 0 |
| Start and build-something paths | 10 | 10 | 0 |
| **All paths** | **165** | **218** | **53** |

Resources: 277 current, of which 120 are on Skill Builder. AWS's training FAQ says [600+ free digital courses](https://aws.amazon.com/training/faqs/), and other AWS pages give other numbers. AWS's 39 Ramp-Up Guides name roughly 500 different Skill Builder items, about a quarter of them marked as paid. About 60 of ours are among them.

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

All 12 have a path. Each page shows the exam's sections and weights, which of our skills match them, and what is left out. Two have no official practice questions in the path, because we could not confirm the address: Machine Learning Engineer and Security. DevOps Engineer links to AWS's preparation plan, which is only partly free.

**Microcredentials.** Hands-on AWS assessments, [free since 2026](https://aws.amazon.com/blogs/training-and-certification/microcredentials-from-aws-are-now-free-heres-why-that-matters/). AWS names ten and all ten have a path. Data Visualization links to [AWS's list](https://skillbuilder.aws/certification/microcredentials), because its own address was not confirmed.

**Badges.** AWS publishes no full list that we found, so "every badge" cannot be claimed. Nine have a path: Cloud Essentials, SimuLearn Cloud Practitioner, SimuLearn AI Practitioner, Cloud Quest Cloud Practitioner, AI-Driven Development Lifecycle, Networking Core, Security Champion, Amazon EKS and Amazon Connect Developer. AWS also mentions badges for compute, Amazon ECS, serverless and Amazon Braket. They are left out until a current address is confirmed.

## 5. Moving between fields

The engine can already plan all 812 moves from one field to another. It leaves out what the learner knows, and none of the 812 has a gap. For example, someone who knows the whole DevOps field needs about 13 hours of study for the whole security field, instead of 26. Study time never goes up because someone knows more. The total sometimes does, because projects that need both fields are larger.

24 of these moves have a ready-made path with a project that needs both fields:

| From | Into |
|---|---|
| Security | Generative AI, machine learning, DevOps, data engineering |
| Machine learning | Generative AI, robotics, healthcare, data engineering |
| Data engineering | Machine learning, generative AI, IoT, security |
| DevOps | Security, machine learning operations, containers, cost |
| Serverless | Generative AI, games |
| Web and mobile | Serverless |
| Networking | Security |
| Robotics | Machine learning |
| Internet of Things | Security |
| Databases | Data engineering |
| Business | Generative AI |

For any other pair, the builder still makes a path. If no project joins the two fields, it says so. For someone who knows all of one field and wants all of another, 37 of the 812 moves have a joining project.

## 6. How to build it

1. **Entry questions.** Built. The builder asks for your fields and levels, then offers going deeper, moving to another field, or a ready-made goal.
2. **Credentials.** Built, except the badges named in section 4.
3. **Mixed projects.** Built: 24.
4. **Split the merged fields** and add the missing ones. Existing skill ids stay, so saved progress survives.
5. **Fill the thin levels**, starting with the nine that have a single resource: foundations, quantum, end-user computing, media and games (advanced), and data engineering, geospatial, games and HPC (beginner).
6. **Keep it current** from AWS's monthly training announcements.

Next is step 4. Its moves, such as data engineering into financial services, follow once those fields exist.

## 7. What "index everything" needs

AWS's [site terms](https://aws.amazon.com/terms/) rule out collecting its catalog by robot, and copying the guides wholesale raises the same question. So full coverage needs AWS's written permission or a data feed. Until then the catalog grows by hand, path by path, and [COVERAGE.md](COVERAGE.md) says what is missing.
