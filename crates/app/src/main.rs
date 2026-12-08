//! The composition root: it wires the pieces together, owns the window and
//! supervises the daemon.
//!
//! The app assembles the UI, starts the daemon, connects the client to it and
//! streams a turn into the window. It holds no product logic — if something
//! here grows beyond wiring, it belongs in `crates/ui` or `crates/core`.

#![forbid(unsafe_code)]

mod supervisor;

use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;
use std::thread;

use async_channel::{Receiver, Sender};
use circulo_client::Client;
use circulo_protocol::{ClientRequest, HistoryTurn, ServerMessage, SessionSummary};
use circulo_ui::{Assets, ReconnectHandler, Shell, Startup};
use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WeakEntity, Window, WindowBounds,
    WindowOptions, point, px, size,
};

/// A draft the composer starts with. It exists so a real provider can be
/// exercised without typing, and so a development session can start from a
/// fixed ask. The window sends nothing on its own.
fn draft() -> String {
    std::env::var("CIRCULO_PROMPT").unwrap_or_default()
}

/// Everything a reconnected window needs from a fresh daemon.
struct Reconnected {
    daemon: supervisor::Daemon,
    receiver: Receiver<ServerMessage>,
    requests: Sender<ClientRequest>,
    session: String,
    history: Vec<HistoryTurn>,
    sessions: Vec<SessionSummary>,
    name: String,
}

fn main() -> ExitCode {
    let daemon = match supervisor::Daemon::start() {
        Ok(daemon) => daemon,
        Err(error) => {
            eprintln!("circulo: {error}");
            return ExitCode::FAILURE;
        }
    };

    let mut client = match Client::connect(daemon.url(), daemon.token()) {
        Ok(client) => client,
        Err(error) => {
            eprintln!("circulo: cannot reach the daemon: {error}");
            return ExitCode::FAILURE;
        }
    };

    let draft = draft();
    let daemon_name = client.daemon().to_owned();

    // Reopen the newest stored session, or start one. A database that cannot be
    // read is not fatal: the window still works, it just starts empty.
    let (session, history, sessions) = match client.list_sessions() {
        Ok(sessions) if !sessions.is_empty() => match client.open_session(&sessions[0].id) {
            Ok(history) => (sessions[0].id.clone(), history, sessions),
            Err(error) => {
                eprintln!("circulo: cannot reopen the last session: {error}");
                match client.start_session(None) {
                    Ok(session) => (session, Vec::new(), Vec::new()),
                    Err(error) => {
                        eprintln!("circulo: cannot open a session: {error}");
                        return ExitCode::FAILURE;
                    }
                }
            }
        },
        _ => match client.start_session(None) {
            Ok(session) => (session, Vec::new(), Vec::new()),
            Err(error) => {
                eprintln!("circulo: cannot open a session: {error}");
                return ExitCode::FAILURE;
            }
        },
    };

    // The client is blocking, so it lives on its own thread and hands messages
    // to the UI. Dropping the receiver ends the thread with the window.
    let (sender, receiver) = async_channel::unbounded();

    // A turn can block on a permission card, and the answer has to reach the
    // daemon while the reader is blocked, so the connection splits in two.
    let (answers_tx, answers_rx) = async_channel::unbounded::<ClientRequest>();
    let (mut client, mut writer) = match client.split() {
        Ok(halves) => halves,
        Err(error) => {
            eprintln!("circulo: cannot split the connection: {error}");
            return ExitCode::FAILURE;
        }
    };

    thread::spawn(move || {
        while let Ok(Some(message)) = client.next_message() {
            if sender.send_blocking(message).is_err() {
                break;
            }
        }
    });

    thread::spawn(move || {
        while let Ok(request) = answers_rx.recv_blocking() {
            let sent = writer.send_request(&request);
            if sent.is_err() {
                break;
            }
        }
    });

    // The daemon is shared so a reconnect can replace it: the window takes the
    // old process, stops it and starts a new one. When the app quits, dropping
    // the cell closes the last daemon's stdin and it winds down.
    let daemon = Rc::new(RefCell::new(Some(daemon)));

    Application::new()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1000.), px(740.)), cx);

            let shell = cx.new(|cx| {
                Shell::new(
                    cx,
                    Startup {
                        receiver: receiver.clone(),
                        requests: answers_tx.clone(),
                        session: session.clone(),
                        draft: draft.clone(),
                        history: history.clone(),
                        sessions: sessions.clone(),
                        daemon: daemon_name.clone(),
                    },
                )
            });

            // The handler needs a handle to the view it updates, so it is
            // installed after the entity exists and before the window opens.
            let reconnect: ReconnectHandler = make_reconnect(shell.downgrade(), Rc::clone(&daemon));
            shell.update(cx, |shell, cx| shell.set_reconnect(reconnect, cx));

            // One window is the whole app: closing it quits, which is what
            // drops the daemon cell and winds the child down. GPUI keeps its
            // run loop alive after the last window closes unless told.
            cx.on_window_closed(|cx| cx.quit()).detach();

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Circulo".into()),
                        appears_transparent: true,
                        traffic_light_position: Some(point(px(16.), px(18.))),
                    }),
                    window_min_size: Some(size(px(980.), px(680.))),
                    ..Default::default()
                },
                move |_, _cx| shell.clone(),
            )
            .expect("the Circulo window should open");

            cx.activate(true);
        });

    ExitCode::SUCCESS
}

/// Builds the callback the banner's Reconnect button calls. It takes the old
/// daemon, restarts the whole chain on a worker thread, and installs the new
/// channels on the UI thread when they are ready.
fn make_reconnect(
    shell: WeakEntity<Shell>,
    daemon: Rc<RefCell<Option<supervisor::Daemon>>>,
) -> ReconnectHandler {
    Rc::new(move |session: String, _window: &mut Window, cx: &mut App| {
        let old = daemon.borrow_mut().take();
        let daemon = Rc::clone(&daemon);
        let shell = shell.clone();
        let (result_tx, result_rx) = async_channel::bounded(1);

        thread::spawn(move || {
            let _ = result_tx.send_blocking(reconnect(old, session));
        });

        cx.spawn(async move |cx| {
            let Ok(result) = result_rx.recv().await else {
                return;
            };
            let _ = shell.update(cx, |shell, cx| match result {
                Ok(connected) => {
                    *daemon.borrow_mut() = Some(connected.daemon);
                    shell.reconnected(
                        connected.receiver,
                        connected.requests,
                        connected.session,
                        connected.history,
                        connected.sessions,
                        connected.name,
                        cx,
                    );
                }
                Err(error) => shell.reconnect_failed(error, cx),
            });
        })
        .detach();
    })
}

/// Stops the old daemon, starts a new one and reopens `session` there. Runs off
/// the UI thread; every failure is a string the banner can show.
fn reconnect(old: Option<supervisor::Daemon>, session: String) -> Result<Reconnected, String> {
    // A daemon that is still alive must stop before its replacement, or the
    // old agent processes would outlive the window.
    drop(old);

    let daemon = supervisor::Daemon::start().map_err(|error| error.to_string())?;
    let mut client = Client::connect(daemon.url(), daemon.token())
        .map_err(|error| format!("cannot reach the new daemon: {error}"))?;
    let name = client.daemon().to_owned();

    let sessions = client
        .list_sessions()
        .map_err(|error| format!("cannot list sessions: {error}"))?;
    if sessions.iter().any(|summary| summary.id == session) {
        match client.open_session(&session) {
            Ok(history) => finish(daemon, name, client, session, history, sessions),
            Err(error) => {
                // The stored session could not be reopened. Starting a fresh
                // one keeps the window usable instead of failing the whole
                // reconnect.
                eprintln!("circulo: cannot reopen the session: {error}");
                start_fresh(daemon, name, client)
            }
        }
    } else {
        start_fresh(daemon, name, client)
    }
}

fn start_fresh(
    daemon: supervisor::Daemon,
    name: String,
    mut client: Client,
) -> Result<Reconnected, String> {
    let session = client
        .start_session(None)
        .map_err(|error| format!("cannot open a session: {error}"))?;
    finish(daemon, name, client, session, Vec::new(), Vec::new())
}

/// Splits the connection and starts the two pump threads, the same shape the
/// startup path uses.
fn finish(
    daemon: supervisor::Daemon,
    name: String,
    client: Client,
    session: String,
    history: Vec<HistoryTurn>,
    sessions: Vec<SessionSummary>,
) -> Result<Reconnected, String> {
    let (message_tx, message_rx) = async_channel::unbounded();
    let (request_tx, request_rx) = async_channel::unbounded();
    let (mut reader, mut writer) = client
        .split()
        .map_err(|error| format!("cannot split the connection: {error}"))?;

    thread::spawn(move || {
        while let Ok(Some(message)) = reader.next_message() {
            if message_tx.send_blocking(message).is_err() {
                break;
            }
        }
    });

    thread::spawn(move || {
        while let Ok(request) = request_rx.recv_blocking() {
            if writer.send_request(&request).is_err() {
                break;
            }
        }
    });

    Ok(Reconnected {
        daemon,
        receiver: message_rx,
        requests: request_tx,
        session,
        history,
        sessions,
        name,
    })
}
