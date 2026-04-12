//! Example: spawn a command with shell expansion (blocking).
//!
//! Run with:
//!
//! ```sh
//! cargo run --example std_expand --features expand
//! ```

use io_notify::{coroutines::send::*, notification::Notification, runtimes::tokio::handle};

#[tokio::main]
async fn main() {
    env_logger::init();

    let notif = Notification {
        summary: "io-notify".into(),
        body: "Hello from tokio!".into(),
    };

    let mut arg = None;
    let mut coroutine = NotifySend::new(notif);

    loop {
        match coroutine.resume(arg.take()) {
            NotifySendResult::Ok => break,
            NotifySendResult::Io { input } => arg = Some(handle(input).await.unwrap()),
            NotifySendResult::Err { err } => panic!("{err}"),
        }
    }
}
