---
attention: live
---
# Local Level 1 readiness storage
A local PostgreSQL database stores one current readiness review per fictional coach. A Rust command can seed learners, record a review, and list readiness with the elapsed days from hire to pass. PostgreSQL rejects review dates before hire dates.

The local reviewer dashboard uses the same three synthetic learners and supports updating the outcome and review date. Pilot authorization is an open decision.
