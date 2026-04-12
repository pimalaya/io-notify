//! Synchronous process runtime backed by [`std::process`].

use notify_rust::error::Result;

use crate::{
    io::{NotifyInput, NotifyOutput},
    notification::Notification,
};

/// Notificationes a [`NotifInput`] request synchronously using
/// [`std::notification`].
pub fn handle(input: NotifyInput) -> Result<NotifyOutput> {
    match input {
        NotifyInput::Send(notif) => notify(notif),
    }
}

/// Spawns a notification and waits for its exit status.
pub fn notify(notif: Notification) -> Result<NotifyOutput> {
    notify_rust::Notification::new()
        .summary(&notif.summary)
        .body(&notif.body)
        .show()?;

    Ok(NotifyOutput::Sent)
}
