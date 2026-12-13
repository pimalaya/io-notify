//! # Hello
//!
//! A coroutine ringing an alarm, run on an application whose notify module
//! prints each notification instead of showing it. README.md shows this
//! file as is.

use io_free::{app, io::Io, run::Run, vocab::Yields};
use io_notify::{NotifyAsk, NotifySend, NotifySendError, NotifySendParams};

/// The protocol: no notification service, no runtime, only requests.
async fn ring<V: Yields<NotifySend>>(io: Io<V>, what: &str) -> Result<(), NotifySendError> {
    let params = NotifySendParams {
        summary: String::from("Alarm"),
        body: format!("Time for {what}"),
        sound_name: Some(String::from("alarm-clock-elapsed")),
    };

    io.notify_send(params).await
}

/// The notify module: a printer here, a D-Bus notification service
/// (io-notify-dbus) elsewhere.
mod printer {
    use io_free::{
        app::{self, Serve},
        buffer::HostBuffers,
        pump::Answer,
        vocab::Yields,
    };
    use io_notify::{NotifySend, NotifySendParams, NotifySlot};

    pub struct Printer;

    impl app::Module<'_> for Printer {
        type Vocab = NotifySend;
        type View = ();

        fn new((): ()) -> Self {
            Self
        }
    }

    impl<V: Yields<NotifySend>> Serve<NotifySend, V> for Printer {
        fn serve<B: HostBuffers>(&mut self, ask: NotifySendParams, answer: Answer<'_, V, B>) {
            let sound = ask.sound_name.as_deref().unwrap_or("none");
            println!("> {}: {} (sound: {sound})", ask.summary, ask.body);
            answer.reply(V::reply(Ok(())));
        }
    }

    pub type Module<'a> = Printer;
    pub type Slot = NotifySlot;
}

app! {
    notify: printer;
}

fn main() {
    let mut app = App::new(&());
    let shown = app.run(|io| ring(io, "tea"));
    println!("< shown: {}", shown.is_ok());
}
