# Coverage report and build plan

Written 31 December 2026, updated 1 January 2027. Our own counts come from the files in `data/`. AWS counts come from AWS pages and carry a link. Steps 1 to 4 of section 6 are built, step 5 is partly done, and step 6 is a proposal.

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

Resources: 598 current, of which 296 are on Skill Builder and 290 are AWS documentation. AWS's training FAQ says [600+ free digital courses](https://aws.amazon.com/training/faqs/), and other AWS pages give other numbers. AWS's 39 Ramp-Up Guides name roughly 500 different Skill Builder items, about a quarter of them marked as paid.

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

**Some fields still rest mostly on AWS documentation.** Financial services, maps and robotics have no Skill Builder course here: we searched and found none that AWS still offers. Public sector, satellite, telecommunications, life sciences, and advertising and marketing have one each.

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
5. **Fill the thin levels.** Partly done: 168 Skill Builder items added in three rounds.

   | | Before | Now |
   |---|--:|--:|
   | Fields with no Skill Builder course | 10 | 3 |
   | Field levels with no Skill Builder course, out of 135 | 75 | 45 |
   | Levels with no resource at all | 4 | 3 |
   | Levels with a single resource | 24 | 14 |
   | Skills taught by one resource only | 31 | 21 |

   Still empty at advanced level: games, media and business. Their advanced paths lean on easier material. We searched for courses on the subjects below and found none, so they are taught from documentation:

   - payments, fraud and resilience for banks
   - 5G and network functions
   - health-data compliance and medical imaging
   - SQL Server and Windows on AWS, beyond the directory service and file servers
   - AWS ParallelCluster, IoT TwinMaker, IoT Greengrass and robotics
   - deploying virtual desktops and streamed applications
   - live game operations, and media architecture

   We have now checked all 299 titles that AWS's guides name and we lacked: 100 were added, 36 were already covered, and 22 are retired or teach a closed service. 137 could not be confirmed. [GUIDE_TITLES.md](GUIDE_TITLES.md) lists them, so a person can look them up in a browser.

   Many of the new links open a Skill Builder search for the title, because the course's own address was not confirmed. Free-only paths skip any course whose price is not confirmed.
6. **Keep it current** from AWS's monthly training announcements, read in a browser or through the search index, not by script. AWS retires courses without updating its guides, so old records need checking too.

Next is the rest of step 5 as AWS publishes courses, then step 6.

## 7. What "index everything" needs

AWS's [site terms](https://aws.amazon.com/terms/) rule out collecting its catalog by robot, and copying the guides wholesale raises the same question. So full coverage needs AWS's written permission or a data feed. Until then the catalog grows by hand, path by path, and [COVERAGE.md](COVERAGE.md) says what is missing.
