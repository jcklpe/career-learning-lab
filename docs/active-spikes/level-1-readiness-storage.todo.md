---
attention: live
---
# Local Level 1 readiness storage implementation and review
See [Level 1 readiness storage](level-1-readiness-storage.md) for scope and [the local setup](../../README.md#try-postgresql-locally) for commands.

## Implemented
- Run PostgreSQL locally with a persistent Docker volume and apply the schema from Rust.
- Seed three fictional learners with pending, needs-practice, and ready states.
- Record a dated outcome and list pass dates and days from hire to readiness.

- Review and update the same records from a browser in explicit local demo mode.

## Verified locally
- A fresh database contained three seeded learners. The CLI rejected an unknown learner and a review before hire.
- Recording a pass for Riley produced 31 days to readiness. Re-seeding and restarting PostgreSQL preserved that result.
- The normal server mode still grades Level 0 and keeps the readiness API disabled.
- Chromium verified saves after reload, calculated days to readiness, keyboard focus, and reflow at 320 pixels. The API rejected a review date before hire and refused a nonlocal host header.
