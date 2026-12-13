---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free's notify module (io-free 6888fc1, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`. This is the notification domain. The repository held the io-socket era's io-notify (a send coroutine with std and tokio runtimes, never published), replaced whole on master; its history stays in git.

The request, its parameters, reply and error came over unchanged in behaviour. What changed is the shape around it:

- paths: `io_free::notify::*` became `io_notify::*`, everything at the crate root;
- the `Io` method `notify_send` became the extension trait `NotifyAsk`: io-free can no longer hold it as an inherent method;
- `NotifySend` implements io-free's `Fallible` (`type Error = NotifySendError`), new: a host fails it with `Answer::fail`, as any fallible request of the family;
- `io_free::slot::Notify` became `NotifySlot`.

io-free had no notification tests of its own beyond the catalogue's; the suite here is new: the request through `NotifyAsk`, a host without a service, a host error kept whole, the request forwarded through a layer.

Capabilities recorded: notify.
