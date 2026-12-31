# Coverage report and build plan

Written 31 December 2026. Our own counts come from the files in `data/`. AWS counts come from AWS pages and carry a link. Steps 1 to 4 of section 6 are built; steps 5 and 6 are a proposal.

## 1. Where the catalog stands

| | Before the split | Now |
|---|--:|--:|
| Fields | 29 | 45 |
| Field paths (beginner, intermediate, advanced) | 87 | 135 |
| Role paths | 13 | 13 |
| Certification paths | 12 | 12 |
| Microcredential paths | 10 | 10 |
| Badge paths | 9 | 10 |
| Field-to-field paths with a mixed project | 24 | 32 |
| Start and build-something paths | 10 | 10 |
| **All paths** | **165** | **222** |

Resources: 430 current, of which 128 are on Skill Builder and 290 are AWS documentation. AWS's training FAQ says [600+ free digital courses](https://aws.amazon.com/training/faqs/), and other AWS pages give other numbers. AWS's 39 Ramp-Up Guides name roughly 500 different Skill Builder items, about a quarter of them marked as paid.

## 2. Fields that were split

| Broad field | Its parts |
|---|---|
| Generative AI and agents | Generative AI applications; AI agents |
| AI and machine learning | Ready-made AI services; ML engineering and MLOps |
| Data and analytics | Data engineering; Analytics and dashboards |
| Security | Identity and access; Threat detection and incident response; Data protection and compliance |
| Operations and governance | Cloud operations and monitoring; Governance |
| Migration and modernisation | Migration; Application modernisation |
| Enterprise systems | Microsoft on AWS; SAP on AWS; VMware on AWS |
| Health and life sciences | Healthcare; Life sciences and genomics |
| Maps and satellite | Maps and geospatial; Satellite and Earth observation |

The broad field can still be picked whole in the builder, the course explorer and the project library.

## 3. Fields that were missing

Added: financial services, manufacturing, telecommunications, public sector and non-profits, advertising and marketing.

**Blockchain was not added.** Its one AWS service, Amazon Managed Blockchain, is [being withdrawn](https://docs.aws.amazon.com/general/latest/gr/sunset_services.html): support ends on 29 September 2027.

A new field is added only if at least three skills can each be taught by a checked resource. Otherwise it stays a topic inside another field.

**Several of the new fields rest on AWS documentation, not courses.** Financial services, telecommunications, public sector, healthcare, Microsoft, maps and satellite have no Skill Builder course here. SAP, VMware, life sciences, application modernisation, and advertising and marketing have one each. Manufacturing and governance have two.

## 4. Credentials

**Certifications.** AWS lists [13](https://docs.aws.amazon.com/aws-certification/latest/examguides/aws-certification-exam-guides.html). Advanced Networking – Specialty [closed on 31 December 2026](https://aws.amazon.com/certification/certified-advanced-networking-specialty/), so 12 remain.

All 12 have a path. Each page shows the exam's sections and weights, which of our skills match them, and what is left out. Two have no official practice questions in the path, because we could not confirm the address: Machine Learning Engineer and Security. DevOps Engineer links to AWS's preparation plan, which is only partly free.

**Microcredentials.** Hands-on AWS assessments, [free since 2026](https://aws.amazon.com/blogs/training-and-certification/microcredentials-from-aws-are-now-free-heres-why-that-matters/). AWS names ten and all ten have a path. Data Visualization links to [AWS's list](https://skillbuilder.aws/certification/microcredentials), because its own address was not confirmed.

**Badges.** AWS publishes no full list that we found, so "every badge" cannot be claimed. Ten have a path: AI-Powered Video Advertising, Cloud Essentials, SimuLearn Cloud Practitioner, SimuLearn AI Practitioner, Cloud Quest Cloud Practitioner, AI-Driven Development Lifecycle, Networking Core, Security Champion, Amazon EKS and Amazon Connect Developer. AWS also mentions badges for compute, Amazon ECS, serverless and Amazon Braket. They are left out until a current address is confirmed.

## 5. Moving between fields

The engine can already plan all 1,980 moves from one field to another. It leaves out what the learner knows, and none of them has a gap. For example, someone who knows the whole DevOps field needs about 21 hours of study for the whole security field, instead of 33. Study time never goes up because someone knows more. The total sometimes does, because projects that need both fields are larger.

32 of these moves have a ready-made path with a project that needs both fields:

| From | Into |
|---|---|
| Security | Generative AI, machine learning, DevOps, data engineering, financial services, public sector |
| Machine learning | Generative AI, robotics, healthcare, data engineering |
| Data and analytics | Machine learning, generative AI, IoT, security, financial services, advertising and marketing |
| DevOps | Security, machine learning operations, containers, cost |
| Serverless | Generative AI, games |
| Web and mobile | Serverless |
| Networking | Security, telecommunications |
| Robotics | Machine learning, manufacturing |
| Internet of Things | Security, manufacturing |
| Research computing | Life sciences |
| Databases | Data engineering |
| Business | Generative AI |

For any other pair, the builder still makes a path. If no project joins the two fields, it says so. For someone who knows all of one field and wants all of another, 62 of the 1,980 moves have a joining project.

## 6. How to build it

1. **Entry questions.** Built. The builder asks for your fields and levels, then offers going deeper, moving to another field, or a ready-made goal.
2. **Credentials.** Built, except the badges named in section 4.
3. **Mixed projects.** Built: 32.
4. **Split the merged fields** and add the missing ones. Built. Existing skill ids stay, so saved progress survives.
5. **Fill the thin levels.** Cost, games, media and business have no resource marked advanced, so their advanced paths lean on intermediate ones. Another 24 levels across 17 fields have a single resource, among them beginner level in public sector, manufacturing, maps, satellite, healthcare and HPC. 31 skills are taught by one resource only. The fields listed at the end of section 3 need courses.
6. **Keep it current** from AWS's monthly training announcements.

Next is step 5.

## 7. What "index everything" needs

AWS's [site terms](https://aws.amazon.com/terms/) rule out collecting its catalog by robot, and copying the guides wholesale raises the same question. So full coverage needs AWS's written permission or a data feed. Until then the catalog grows by hand, path by path, and [COVERAGE.md](COVERAGE.md) says what is missing.
