//! # Notification request
//!
//! The notification asked reaches the host whole and its reply the
//! coroutine, a host without a notification service or failing reaches the
//! coroutine as its error, which goes on, and the request forwards through
//! a layer.

use std::{
    error::Error,
    future::Future,
    io,
    pin::{Pin, pin},
};

use io_free::{
    buffer::ReadBufferNone,
    forward::Forward,
    io::Io,
    pump::{Pump, PumpState},
    vocab,
    vocab::{Request, Yields},
};
use io_notify::*;

/// Logs a line, a request of this test alone.
pub enum Log {}

impl Request for Log {
    type Params = String;
    type Output<'a> = ();
}

vocab! {
    App, AppYield, AppOutput {
        Notify(NotifySend),
        Log(Log),
    }
}

vocab! {
    Desktop, DesktopYield, DesktopOutput {
        Notify(NotifySend),
    }
}

/// The notification of an alarm.
fn alarm(body: &str) -> NotifySendParams {
    NotifySendParams {
        summary: String::from("Alarm"),
        body: String::from(body),
        sound_name: Some(String::from("alarm-clock-elapsed")),
    }
}

/// Shows `params` through a vocabulary bound by the request only.
async fn send<V: Yields<NotifySend>>(
    io: Io<V>,
    params: NotifySendParams,
) -> Result<(), NotifySendError> {
    io.notify_send(params).await
}

/// Runs `coroutine` over [`Desktop`], answering each notification with
/// `reply`, failures through `Answer::fail`, and records them.
fn host<F, R>(coroutine: F, mut reply: R) -> (F::Output, Vec<NotifySendParams>)
where
    F: Future,
    R: FnMut(&NotifySendParams) -> Result<(), NotifySendError>,
{
    let coroutine = pin!(coroutine);
    let mut pump = Pump::<Desktop, _, _>::new(coroutine, ReadBufferNone::default());
    let mut shown = Vec::new();

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: DesktopYield::Notify(params),
                answer,
            } => {
                let reply = reply(&params);
                shown.push(params);

                match reply {
                    Ok(()) => answer.reply(DesktopOutput::Notify(Ok(()))),
                    Err(err) => answer.fail::<NotifySend>(err),
                }
            }
            PumpState::Complete(output) => break output,
        }
    };

    (output, shown)
}

#[test]
fn the_notification_reaches_the_host_whole() {
    let coroutine = send(Io::<Desktop>::new(), alarm("tea"));
    let (output, shown) = host(coroutine, |_| Ok(()));

    assert!(output.is_ok());
    assert_eq!(shown, [alarm("tea")]);
    assert_eq!(shown[0].sound_name.as_deref(), Some("alarm-clock-elapsed"));
}

#[test]
fn a_host_without_a_service_says_so_and_the_coroutine_goes_on() {
    let coroutine = async {
        let io = Io::<Desktop>::new();
        let first = send(io, alarm("tea")).await;
        let second = send(io, NotifySendParams::default()).await;
        (first, second)
    };

    let (output, shown) = host(coroutine, |params| match params.body.as_str() {
        "tea" => Err(NotifySendError::Unavailable),
        _ => Ok(()),
    });

    let (first, second) = output;
    let err = first.unwrap_err();
    assert!(matches!(err, NotifySendError::Unavailable));
    assert_eq!(err.to_string(), "No notification service on the host");
    assert!(err.source().is_none());
    assert!(second.is_ok());
    assert_eq!(shown.len(), 2);
}

#[test]
fn a_failure_keeps_the_host_error_whole() {
    let coroutine = send(Io::<Desktop>::new(), alarm("tea"));
    let (output, _) = host(coroutine, |_| {
        let err = io::Error::new(io::ErrorKind::ConnectionRefused, "no bus");
        Err(NotifySendError::failed(err))
    });

    let err = output.unwrap_err();
    assert!(matches!(err, NotifySendError::Failed(_)));
    assert_eq!(err.to_string(), "Notification request failed");

    let source = err.source().unwrap().downcast_ref::<io::Error>().unwrap();
    assert_eq!(source.kind(), io::ErrorKind::ConnectionRefused);
    assert_eq!(source.to_string(), "no bus");
}

/// A layer over `App` answering the logs itself and passing the
/// notification down, `inner` pinned by the caller.
async fn logger<F: Future>(inner: Pin<&mut F>, logged: &mut Vec<String>) -> F::Output {
    let mut pump = Pump::<App, _, _>::new(inner, ReadBufferNone::default());

    loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ask,
                answer,
            } => match ask {
                AppYield::Notify(params) => {
                    NotifySend::forward(Io::<Desktop>::new(), params, answer).await
                }
                AppYield::Log(line) => {
                    logged.push(line);
                    answer.reply(AppOutput::Log(()));
                }
            },
            PumpState::Complete(output) => break output,
        }
    }
}

#[test]
fn the_request_forwards_through_a_layer() {
    let inner = async {
        let io = Io::<App>::new();
        let shown = send(io, alarm("tea")).await;
        let refused = send(io, alarm("bed")).await;
        let line = format!("{shown:?} {}", refused.is_err());
        io.r#yield::<Log, _, _>(line, |()| ()).await;
        (shown, refused)
    };

    let mut logged = Vec::new();
    let inner = pin!(inner);
    let coroutine = logger(inner, &mut logged);

    let ((shown, refused), seen) = host(coroutine, |params| match params.body.as_str() {
        "tea" => Ok(()),
        _ => Err(NotifySendError::Unavailable),
    });

    assert!(shown.is_ok());
    assert!(matches!(refused, Err(NotifySendError::Unavailable)));
    assert_eq!(seen, [alarm("tea"), alarm("bed")]);
    assert_eq!(logged, ["Ok(()) true"]);
}
