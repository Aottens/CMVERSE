//! The WebSocket server for the apps. After CMDMX (`cmdmx-daemon/src/ipc.rs`, `spawn_server_with` and
//! `refuse_origin`), but with a reading thread that blocks and a writing thread with a bounded queue per
//! client, so one app that stops reading holds up no one (ENG-05).

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::protocol::{Role, WebSocketConfig};
use tungstenite::{Message, WebSocket};

use crate::log;

/// What a client thread tells the main loop.
pub enum Event {
    /// `true` when it came on the path of the output.
    Connected(u64, bool, SyncSender<Message>),
    Message(u64, Message),
    Gone(u64),
    /// The saver: `true` when what is on cannot be saved, `false` when it can again.
    Saving(bool),
    /// The saver of the routes (OUT-13): the same, for `routes.json`.
    SavingRoutes(bool),
    /// The writer of the library (ENG-09): the same, for `library.sqlite`.
    SavingLibrary(bool),
    /// The writer of the library committed: the snapshots up to this number are on the disk (SNG-18).
    LibraryWritten(u64),
    /// From the thread of an import: the app's id, which of its imports, and what it says.
    Import(u64, u64, crate::import::Said),
    /// The folder thread: `true` when edits cannot be delivered to the library folder, `false` when they can again.
    Folder(bool),
    /// The daily copy of the library cannot be made (true) or can again.
    Copying(bool),
    /// The watch: what the operator should hear about the output.
    Watch(crate::watch::Notice),
    /// The watch is done with quitting: the daemon ends.
    Done,
}

/// Messages waiting for one app; a full queue means it does not keep up.
const QUEUE: usize = 64;

/// Listens on this computer alone and serves every connection on threads of its own.
pub fn start(port: u16, events: SyncSender<Event>) -> io::Result<SocketAddr> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    let addr = listener.local_addr()?;
    std::thread::Builder::new()
        .name("listener".into())
        .spawn(move || {
            let mut id = 0u64;
            for stream in listener.incoming() {
                let stream = match stream {
                    Ok(stream) => stream,
                    Err(e) => {
                        log(format_args!("accept failed: {e}"));
                        std::thread::sleep(Duration::from_millis(100)); // no busy loop
                        continue;
                    }
                };
                id = id.wrapping_add(1);
                let (events, n) = (events.clone(), id);
                // A failed spawn only loses this one client.
                let _ = std::thread::Builder::new()
                    .name("client".into())
                    .spawn(move || {
                        // A panic closes only this client.
                        if catch_unwind(AssertUnwindSafe(|| serve(stream, n, &events))).is_err() {
                            log("a client thread panicked; its connection is closed");
                        }
                        let _ = events.send(Event::Gone(n));
                    });
            }
        })?;
    Ok(addr)
}

/// ENG-11: browsers always send an Origin header; refuse those.
#[allow(clippy::result_large_err)] // the error type is dictated by tungstenite's callback trait
fn refuse_origin(req: &Request, resp: Response) -> Result<Response, ErrorResponse> {
    if req.headers().contains_key("origin") {
        let mut refusal = ErrorResponse::new(Some("browser origins are not allowed".into()));
        *refusal.status_mut() = tungstenite::http::StatusCode::FORBIDDEN;
        return Err(refusal);
    }
    Ok(resp)
}

/// Reads from its own socket handle; every write goes through one lock, so the frames of the two
/// threads never mix (tungstenite hands over whole frames).
struct Half {
    read: TcpStream,
    write: Arc<Mutex<TcpStream>>,
}

impl Half {
    fn lock(&self) -> std::sync::MutexGuard<'_, TcpStream> {
        self.write.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Read for Half {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.read.read(buf)
    }
}

impl Write for Half {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.lock().write_all(buf).map(|()| buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.lock().flush()
    }
}

fn serve(stream: TcpStream, id: u64, events: &SyncSender<Event>) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    // A half request must not keep a thread for ever; once connected the thread blocks.
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let config = WebSocketConfig::default()
        .max_message_size(Some(1 << 20))
        .max_frame_size(Some(1 << 20));
    let write = Arc::new(Mutex::new(stream.try_clone()?));
    let writer_half = Half {
        read: stream.try_clone()?,
        write: write.clone(),
    };
    let reader_half = Half {
        read: stream,
        write,
    };
    // The path tells an output from an app; the Origin check is the same for both.
    let mut output = false;
    let check = |req: &Request, resp: Response| {
        output = req.uri().path() == "/output";
        refuse_origin(req, resp)
    };
    let Ok(mut reader) = tungstenite::accept_hdr_with_config(reader_half, check, Some(config))
    else {
        return Ok(());
    };
    reader.get_ref().read.set_read_timeout(None)?;
    let writer = WebSocket::from_raw_socket(writer_half, Role::Server, Some(config));
    let (queue, rx) = sync_channel(QUEUE);
    std::thread::Builder::new()
        .name("client-writer".into())
        .spawn(move || {
            if catch_unwind(AssertUnwindSafe(|| write_all(writer, &rx))).is_err() {
                log("a client writer panicked; its connection is closed");
            }
        })?;
    if events.send(Event::Connected(id, output, queue)).is_err() {
        return Ok(());
    }
    while let Ok(message) = reader.read() {
        if matches!(message, Message::Text(_) | Message::Binary(_))
            && events.send(Event::Message(id, message)).is_err()
        {
            break;
        }
    }
    Ok(())
}

/// Ends when the main loop lets the client go (drops its queue) or a write fails; then the socket is shut
/// down, which wakes the reading thread.
fn write_all(mut ws: WebSocket<Half>, rx: &Receiver<Message>) {
    for message in rx {
        if ws.send(message).is_err() {
            break;
        }
    }
    let _ = ws.get_ref().read.shutdown(Shutdown::Both);
}
