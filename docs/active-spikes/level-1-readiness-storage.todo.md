---
attention: live
---
# Local Level 1 readiness storage implementation and review
See [Level 1 readiness storage](level-1-readiness-storage.md) for scope and [the local setup](../../README.md#try-postgresql-locally) for commands.

## Implemented
- Run PostgreSQL locally with a persistent Docker volume and apply the schema from Rust.
- Seed three fictional learners with pending, needs-practice, and ready states.
- Record a dated outcome and list pass dates and days from hire to readiness.

## Verified locally
- A fresh database contained three seeded learners. The CLI rejected an unknown learner and a review before hire.
- Recording a pass for Riley produced 31 days to readiness. Re-seeding and restarting PostgreSQL preserved that result.
- The rebuilt server still grades Level 0 and exposes no readiness endpoint.
