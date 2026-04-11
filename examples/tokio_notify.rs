//! Example: spawn a command with shell expansion (blocking).
//!
//! Run with:
//!
//! ```sh
//! cargo run --example std_expand --features expand
//! ```

use io_notification::{coroutines::notify::*, runtimes::tokio::handle};

#[tokio::main]
async fn main() {
    env_logger::init();

    let mut arg = None;
    let mut coroutine = Notify::new("Test", "Hello from tokio!");

    loop {
        match coroutine.resume(arg.take()) {
            NotifyResult::Ok => break,
            NotifyResult::Io { input } => arg = Some(handle(input).await.unwrap()),
            NotifyResult::Err { err } => panic!("{err}"),
        }
    }
}
