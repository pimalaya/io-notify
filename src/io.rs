//! Process input and output.

use crate::notification::Notification;

/// Process input emitted by [coroutines] and processed by [runtimes].
///
/// Represents all the possible operations that a process coroutine
/// can ask for. Runtimes must handle all variants and return a
/// matching [`ProcessOutput`].
///
/// [coroutines]: crate::coroutines
/// [runtimes]: crate::runtimes
#[derive(Debug)]
pub enum NotifyInput {
    /// Request to spawn a process and wait for its exit status.
    Send(Notification),
}

/// Process output returned by [runtimes] after processing a
/// [`ProcessInput`].
///
/// Each variant corresponds to the matching [`ProcessInput`] variant
/// and carries the data produced by the I/O operation.
///
/// [runtimes]: crate::runtimes
#[derive(Debug)]
pub enum NotifyOutput {
    /// Response to a [`ProcessInput::Spawn`] request.
    Sent,
}
