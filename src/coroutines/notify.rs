//! I/O-free coroutine to spawn a process and wait for its exit
//! status.

use core::mem;

use alloc::string::{String, ToString};
use log::{debug, trace};
use thiserror::Error;

use crate::io::{NotificationInput, NotificationOutput};

/// Error emitted by the [`Notify`] coroutine.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum NotifyError {
    /// The coroutine received an unexpected [`ProcessOutput`] variant.
    #[error("Invalid notify arg {arg} for state {state}")]
    Invalid { arg: String, state: String },
}

/// Result emitted on each step of the [`Notify`] coroutine.
#[derive(Debug)]
pub enum NotifyResult {
    /// The coroutine has successfully terminated its progression.
    Ok,
    /// A process I/O needs to be performed to make the coroutine
    /// progress.
    Io { input: NotificationInput },
    /// The coroutine encountered an unrecoverable error.
    Err { err: NotifyError },
}

#[derive(Clone, Debug)]
enum State {
    Notify { summary: String, body: String },
    Pending,
    Done,
}

/// I/O-free coroutine for notifying a process and waiting for its exit
/// status.
///
/// Use this when you only care about whether the process succeeded or
/// failed. To also capture stdout and stderr, see [`NotifyOut`].
///
/// [`NotifyOut`]: super::notify_out::NotifyOut
#[derive(Debug)]
pub struct Notify {
    state: State,
}

impl Notify {
    /// Creates a new coroutine that will notify the given command.
    pub fn new(summary: impl ToString, body: impl ToString) -> Self {
        trace!("prepare notification");

        let summary = summary.to_string();
        let body = body.to_string();
        let state = State::Notify { summary, body };

        Self { state }
    }

    /// Makes the notify progress.
    pub fn resume(&mut self, arg: Option<NotificationOutput>) -> NotifyResult {
        match (&mut self.state, arg) {
            (State::Notify { summary, body }, None) => {
                trace!("wants notification I/O to notify");
                let summary = mem::take(summary);
                let body = mem::take(body);
                let input = NotificationInput::Notify { summary, body };
                self.state = State::Pending;
                NotifyResult::Io { input }
            }
            (State::Pending, Some(NotificationOutput::Notified)) => {
                debug!("resume after notifying");
                self.state = State::Done;
                NotifyResult::Ok
            }
            (state, arg) => {
                let state = format!("{state:?}");
                let arg = format!("{arg:?}");
                let err = NotifyError::Invalid { arg, state };
                NotifyResult::Err { err }
            }
        }
    }
}
