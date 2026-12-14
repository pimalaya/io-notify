---
cairn: tasks
change: two-level-tests
---

# Tasks

- [x] Owner rulings on Q1 (family Q6): ruled on 2026-12-14 (family ruling 10), the H tests stay in tests/.
- [ ] Owner ruling on Q2 (readme, family-wide): open.
- [x] Rewrite a_failure_keeps_the_host_error_whole as a unit test of `NotifySendError::failed` (message, source downcast) in the test module closing src/lib.rs.
- [ ] Move readme_shows_the_hello_example as ruled in Q2; delete tests/readme.rs. Left as is until Q2 is ruled.
- [x] The 3 H tests and `host` as ruled in Q1: they stay in tests/notify.rs, `host` the crate's one hand driver.
- [x] Gate: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings` (and default features), `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 0, notify 4, readme 1) and after (lib 1, notify 3, readme 1), both feature sets.
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q2 is ruled and carried out.
