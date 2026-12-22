---
attention: live
---
# Local Level 1 readiness storage
A local PostgreSQL database stores one current readiness review per fictional coach. A Rust command can seed learners, record a review, and list readiness with the elapsed days from hire to pass. PostgreSQL rejects review dates before hire dates.

This slice tests persistent data with three synthetic learners. A reviewer interface and authorization design are open for a pilot.
