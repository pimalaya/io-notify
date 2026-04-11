//! Synchronous process runtime backed by [`std::process`].

use notify_rust::{Notification, error::Result};

use crate::io::{NotificationInput, NotificationOutput};

/// Notificationes a [`NotificationInput`] request synchronously using
/// [`std::notification`].
pub fn handle(input: NotificationInput) -> Result<NotificationOutput> {
    match input {
        NotificationInput::Notify { summary, body } => notify(summary, body),
    }
}

/// Spawns a notification and waits for its exit status.
pub fn notify(summary: String, body: String) -> Result<NotificationOutput> {
    Notification::new().summary(&summary).body(&body).show()?;
    Ok(NotificationOutput::Notified)
}
