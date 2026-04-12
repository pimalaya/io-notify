//! I/O-free coroutine to spawn a process and wait for its exit
//! status.

use core::mem;

use log::trace;
use thiserror::Error;

use crate::{
    io::{NotifyInput, NotifyOutput},
    notification::Notification,
};

/// Error emitted by the [`Notify`] coroutine.
#[derive(Debug, Error)]
pub enum NotifySendError {
    #[error("Invalid notify arg {arg:?} for state {state:?}")]
    Invalid {
        arg: Option<NotifyOutput>,
        state: NotifySendState,
    },
}

/// Result emitted on each step of the [`Notify`] coroutine.
#[derive(Debug)]
pub enum NotifySendResult {
    /// The coroutine has successfully terminated its progression.
    Ok,
    /// A process I/O needs to be performed to make the coroutine
    /// progress.
    Io { input: NotifyInput },
    /// The coroutine encountered an unrecoverable error.
    Err { err: NotifySendError },
}

#[derive(Clone, Debug, Default)]
pub enum NotifySendState {
    WantsSend(Notification),
    Sending,
    Sent,
    #[default]
    Invalid,
}

/// I/O-free coroutine for notifying a process and waiting for its exit
/// status.
///
/// Use this when you only care about whether the process succeeded or
/// failed. To also capture stdout and stderr, see [`NotifyOut`].
///
/// [`NotifyOut`]: super::notify_out::NotifyOut
#[derive(Debug)]
pub struct NotifySend {
    state: NotifySendState,
}

impl NotifySend {
    /// Creates a new coroutine that will notify the given command.
    pub fn new(notif: Notification) -> Self {
        trace!("prepares notification for sending: {notif:?}");
        let state = NotifySendState::WantsSend(notif);
        Self { state }
    }

    /// Makes the notify progress.
    pub fn resume(&mut self, arg: Option<NotifyOutput>) -> NotifySendResult {
        match (mem::take(&mut self.state), arg) {
            (NotifySendState::WantsSend(n), None) => {
                trace!("wants I/O to send notification");
                let input = NotifyInput::Send(n);
                self.state = NotifySendState::Sending;
                NotifySendResult::Io { input }
            }
            (NotifySendState::Sending, Some(NotifyOutput::Sent)) => {
                trace!("resumes after sending notification");
                self.state = NotifySendState::Sent;
                NotifySendResult::Ok
            }
            (state, arg) => {
                let err = NotifySendError::Invalid { arg, state };
                NotifySendResult::Err { err }
            }
        }
    }
}
