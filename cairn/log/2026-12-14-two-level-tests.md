---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels

GUIDELINES tests-002 and the family rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) carried out, all but the readme row, which waits on the family-wide question Q2 of the change (left active).

- a_failure_keeps_the_host_error_whole left tests/notify.rs for the test module closing src/lib.rs: a unit test of `NotifySendError::failed` built on an `io::Error`, its message and its source downcast, with no pump.
- The three tests of tests/notify.rs driving a `Pump` by hand stay there, `host` the crate's one hand driver (ruling 10).
- tests/readme.rs stays until Q2 is ruled.

Counts per binary, default and all features alike: lib 0 to 1, notify 4 to 3, readme 1 to 1. No production code, seam or fake changed: the crate had none.
