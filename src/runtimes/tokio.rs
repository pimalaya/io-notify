//! Synchronous process runtime backed by [`std::process`].

use notify_rust::Notification;
use thiserror::Error;

use crate::io::{NotificationInput, NotificationOutput};

#[derive(Debug, Error)]
pub enum NotificationTokioError {
    #[error(transparent)]
    Notify(#[from] notify_rust::error::Error),
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
}

/// Notificationes a [`NotificationInput`] request synchronously using
/// [`std::notification`].
pub async fn handle(
    input: NotificationInput,
) -> Result<NotificationOutput, NotificationTokioError> {
    match input {
        #[cfg(target_os = "macos")]
        NotificationInput::Notify { summary, body } => notify(summary, body).await,
        #[cfg(not(target_os = "macos"))]
        NotificationInput::Notify { summary, body } => notify(summary, body).await,
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub async fn notify(
    summary: String,
    body: String,
) -> Result<NotificationOutput, NotificationTokioError> {
    tokio::task::spawn_blocking(move || Notification::new().summary(&summary).body(&body).show())
        .await??;

    Ok(NotificationOutput::Notified)
}

#[cfg(not(target_os = "macos"))]
#[cfg(not(target_os = "windows"))]
pub async fn notify(
    summary: String,
    body: String,
) -> Result<NotificationOutput, NotificationTokioError> {
    Notification::new()
        .summary(&summary)
        .body(&body)
        .show_async()
        .await?;

    Ok(NotificationOutput::Notified)
}
