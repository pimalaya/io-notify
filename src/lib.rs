#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-notify
//!
//! The notification request of [io-free] coroutines: one desktop
//! notification shown by the host ([`NotifySend`]), so a coroutine talks to
//! no notification service of its own and stays `no_std`. The request
//! only: a host performs it (io-notify-dbus, io-notify-zbus, say), a layer
//! may answer it as a coroutine (a log of notifications in a test).
//!
//! The request routes to the slot [`NotifySlot`]. A coroutine asks it
//! through [`NotifyAsk`] on its [`Io`] token, bound by
//! [`Yields<NotifySend>`].
//!
//! ## Failures
//!
//! A notification that cannot be shown fails with a [`NotifySendError`],
//! [`NotifySendError::Unavailable`] when no notification service answers
//! the host: the coroutine goes on.
//!
//! ## Hosts
//!
//! A host matches the request, alone or in a vocabulary, and answers with
//! [`Answer::reply`], or fails it with [`Answer::fail`] ([`NotifySend`] is
//! [`Fallible`] with [`NotifySendError`]).
//!
//! ## Layers
//!
//! The request passes one level down ([`Forward`]), its reply going up as
//! is.
//!
//! [io-free]: https://docs.rs/io-free
//! [`Answer::fail`]: io_free::pump::Answer::fail
//! [`Answer::reply`]: io_free::pump::Answer::reply
//! [`Fallible`]: io_free::vocab::Fallible
//! [`Forward`]: io_free::forward::Forward
//! [`Io`]: io_free::io::Io
//! [`Yields<NotifySend>`]: io_free::vocab::Yields

extern crate alloc;

use core::{error::Error, fmt, future::Future};

use alloc::{string::String, sync::Arc};

use io_free::{
    buffer::HostBuffers,
    driver::Yielding,
    forward::{Forward, owned},
    io::{AsIs, Io},
    pump::Answer,
    slot::Route,
    vocab::{Fallible, Request, Vocab, Yields},
};

/// The slot of the notification request: the host's notification service.
pub enum NotifySlot {}

/// Why a notification could not be shown: the coroutine goes on.
#[derive(Clone, Debug)]
pub enum NotifySendError {
    /// No notification service answered the host.
    Unavailable,
    /// The host's own error, whole: it is this error's source.
    Failed(Arc<dyn Error + Send + Sync>),
}

impl NotifySendError {
    /// Wraps the host's own error, keeping its source chain.
    pub fn failed(err: impl Error + Send + Sync + 'static) -> Self {
        Self::Failed(Arc::new(err))
    }
}

impl fmt::Display for NotifySendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => f.write_str("No notification service on the host"),
            Self::Failed(_) => f.write_str("Notification request failed"),
        }
    }
}

impl Error for NotifySendError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Unavailable => None,
            Self::Failed(err) => Some(&**err),
        }
    }
}

/// What [`NotifySend`] asks.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NotifySendParams {
    /// The one-line summary, the notification's title.
    pub summary: String,
    /// The text under it.
    pub body: String,
    /// The sound played with it, a name of the freedesktop sound naming
    /// specification such as `alarm-clock-elapsed` (the `sound-name`
    /// hint); `None` for the service's own choice.
    pub sound_name: Option<String>,
}

/// Shows one desktop notification.
pub enum NotifySend {}

impl Request for NotifySend {
    type Params = NotifySendParams;
    type Output<'a> = Result<(), NotifySendError>;
}

/// A notification fails with a [`NotifySendError`].
impl Fallible for NotifySend {
    type Error = NotifySendError;

    fn fail<'a>(err: NotifySendError) -> Self::Output<'a> {
        Err(err)
    }
}

/// The notification request goes to [`NotifySlot`].
impl Route for NotifySend {
    type Slot = NotifySlot;
}

/// The reply owns its data: it goes up as is.
impl Forward for NotifySend {
    fn forward<V, W, B>(
        io: Io<V>,
        ask: NotifySendParams,
        answer: Answer<'_, W, B>,
    ) -> impl Future<Output = ()>
    where
        V: Yields<Self>,
        W: Yields<Self>,
        B: HostBuffers,
    {
        owned::<Self, _, _, _, _>(io, ask, answer)
    }
}

/// The notification request, asked through the [`Io`] token.
///
/// Implemented for every `Io`: bring it in scope (`use io_notify::NotifyAsk`)
/// and ask `io.notify_send(...)`, which holds when the vocabulary yields
/// [`NotifySend`].
pub trait NotifyAsk: Copy {
    /// The vocabulary the token asks over.
    type Vocab: Vocab;

    /// Shows the notification `params` describe.
    fn notify_send(
        self,
        params: NotifySendParams,
    ) -> Yielding<Self::Vocab, NotifySend, AsIs<Result<(), NotifySendError>>>
    where
        Self::Vocab: Yields<NotifySend>;
}

impl<V: Vocab> NotifyAsk for Io<V> {
    type Vocab = V;

    fn notify_send(
        self,
        params: NotifySendParams,
    ) -> Yielding<V, NotifySend, AsIs<Result<(), NotifySendError>>>
    where
        V: Yields<NotifySend>,
    {
        Yielding::new(params, |reply| reply)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use core::error::Error;

    use alloc::string::ToString;
    use std::io;

    use crate::NotifySendError;

    #[test]
    fn a_failure_keeps_the_host_error_whole() {
        let err = io::Error::new(io::ErrorKind::ConnectionRefused, "no bus");
        let err = NotifySendError::failed(err);

        assert!(matches!(err, NotifySendError::Failed(_)));
        assert_eq!(err.to_string(), "Notification request failed");

        let source = err.source().unwrap().downcast_ref::<io::Error>().unwrap();
        assert_eq!(source.kind(), io::ErrorKind::ConnectionRefused);
        assert_eq!(source.to_string(), "no bus");
    }
}
