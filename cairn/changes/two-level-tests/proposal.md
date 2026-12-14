---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations. This proposal is the inventory; it changes no code.

io-notify holds one request only: no host, no I/O. Its integration level lives in io-notify-dbus and io-notify-rust. The tests of tests/notify.rs drive a `Pump` by hand, each yield answered in process by a closure (`host`): hand drivers, not fakes. Their place is the family's open question Q6.

## Summary

Pure unit tests in src/: 0.

Classified: 5 tests, all in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 0 | |
| U, unit | 2 | notify.rs 1, readme.rs 1 |
| H, hand driver in tests/ | 3 | notify.rs 3 |
| F, C, O, P, G | 0 | |
| I, integration | 0 | |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, notify 4, readme 1. After, Q6 answered "stay": lib 2, notify 3, readme gone. Q6 answered "move": lib 5, the notify and readme binaries gone.

## Tables

### tests/notify.rs

The driver is `host` (lines 63-93): 31 lines, a `Pump` over `Desktop` resumed by the test, each reply from the test's closure, failures through `Answer::fail`.

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| the_notification_reaches_the_host_whole | H | `NotifySendParams` reaches `host` whole, its sound included. | Q6 |
| a_host_without_a_service_says_so_and_the_coroutine_goes_on | H | `Unavailable` through `Answer::fail`, its message, and a second notification after it. | Q6 |
| a_failure_keeps_the_host_error_whole | U | Pins `NotifySendError::failed`, its message and its source downcast; the coroutine path is the one of the test above. | src/lib.rs test module, on a built `NotifySendError::failed(io::Error)` |
| the_request_forwards_through_a_layer | H | The `logger` layer (lines 145-167) forwarding by `NotifySend::forward`, under `host`. | Q6 |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module; family question Q2 |

## Test-only code

Production code: none. No `#[cfg(test)]` item, no test-only constructor or constant in src/lib.rs.

Fakes in tests/: none. `host` is a hand driver; `logger` is a layer, the code under test.

## Integration gaps

None in this crate: it holds no I/O. Real notification services are io-notify-dbus's and io-notify-rust's.

## Questions for the owner

- Q1 (family Q6): the 3 H tests stay in tests/notify.rs, or move to the test module of src/lib.rs with `host` copied there.
- Q2 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
