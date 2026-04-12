//! Synchronous process runtime backed by [`std::process`].

use thiserror::Error;

use crate::{
    io::{NotifyInput, NotifyOutput},
    notification::Notification,
};

#[derive(Debug, Error)]
pub enum NotificationTokioError {
    #[error(transparent)]
    Notify(#[from] notify_rust::error::Error),
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
}

/// Notificationes a [`NotifyInput`] request synchronously using
/// [`std::notification`].
pub async fn handle(input: NotifyInput) -> Result<NotifyOutput, NotificationTokioError> {
    match input {
        #[cfg(target_os = "macos")]
        NotifyInput::Send(notif) => notify(notif).await,
        #[cfg(not(target_os = "macos"))]
        NotifyInput::Send(notif) => notify(notif).await,
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub async fn notify(notif: Notification) -> Result<NotifyOutput, NotificationTokioError> {
    tokio::task::spawn_blocking(move || {
        notify_rust::Notification::new()
            .summary(&notif.summary)
            .body(&notif.body)
            .show()
    })
    .await??;

    Ok(NotifyOutput::Sent)
}

#[cfg(not(target_os = "macos"))]
#[cfg(not(target_os = "windows"))]
pub async fn notify(notif: Notification) -> Result<NotifyOutput, NotificationTokioError> {
    notify_rust::Notification::new()
        .summary(&notif.summary)
        .body(&notif.body)
        .show_async()
        .await?;

    Ok(NotifyOutput::Sent)
}
