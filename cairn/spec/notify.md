---
cairn: spec
capability: notify
status: current
---

# Notifications

The notification request of io-notify, how a coroutine asks it, how it fails and how it passes through a layer. A host performs it (io-notify-dbus, io-notify-zbus), a layer may answer it as a coroutine; io-free knows none of it.

### Requirement: The request lives at the crate root

`NotifySend`, its parameters `NotifySendParams`, its error `NotifySendError` and `NotifySlot` SHALL live at the crate root. A coroutine SHALL ask it through `NotifyAsk::notify_send(params)`, implemented for every `io_free::io::Io`, bound by `io_free::vocab::Yields<NotifySend>`. The request SHALL route to `NotifySlot`. No module SHALL re-export another's items.

#### Scenario: An alarm imported
- GIVEN a coroutine ringing an alarm
- WHEN it imports the request
- THEN it names `io_notify::NotifySend`, and `notify_send` comes with `io_notify::NotifyAsk` in scope

### Requirement: Notifications are asked of the host

`NotifySend` SHALL ask the host to show one notification, a summary, a body and an optional sound named by the freedesktop sound naming specification (`NotifySendParams::sound_name`, such as `alarm-clock-elapsed`). Its reply SHALL be a `Result` over `NotifySendError`: `Unavailable` when no notification service answers, `Failed` keeping the host's error whole as its source; the coroutine SHALL go on. `NotifySend` SHALL implement `io_free::vocab::Fallible` with `NotifySendError`, so a host fails it with `Answer::fail`.

#### Scenario: No notification service
- GIVEN a host with no notification service
- WHEN a coroutine asks `NotifySend`
- THEN it gets `NotifySendError::Unavailable` and goes on

#### Scenario: An alarm asking its sound
- GIVEN a coroutine asking `NotifySend` with `sound_name` set to `alarm-clock-elapsed`
- WHEN its notify module answers it
- THEN the module sees the sound name with the summary and the body

### Requirement: The request forwards

`NotifySend` SHALL implement `io_free::forward::Forward`, its reply going up as is.

#### Scenario: A layer over a coroutine showing notifications
- GIVEN a layer answering requests of its own and forwarding `NotifySend` below
- WHEN its inner coroutine shows two notifications, the host refusing the second
- THEN both reach the host below whole, and the inner coroutine gets `Ok`, then `Unavailable`
