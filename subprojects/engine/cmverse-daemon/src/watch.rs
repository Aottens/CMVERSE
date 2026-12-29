//! The watch between daemon and output (ENG-05, ENG-06, ENG-07): starts the output when none is there, starts it
//! again when it stops, and stops it at *Quit*. One thread of its own, so the main loop never waits for a process.
//! The waits after CMDMX's `media::backoff`, but the first start after a stop is at once.

use std::fs::OpenOptions;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::time::{Duration, Instant};

use crate::log;
use crate::server::Event;

/// What the operator should hear about the output; the main loop turns it into lines of `messages`.
pub enum Notice {
    /// It stopped and was started again; goes when a live command works.
    Restarted,
    /// It keeps stopping, or no longer does.
    Keeps(bool),
    /// It cannot be started, in words; `None` when a start works.
    Cannot(Option<String>),
}

/// What the main loop tells the watch.
pub enum Tell {
    /// How many outputs are connected now.
    Outputs(usize),
    Quit,
}

/// What the watch starts, and where.
pub struct Spec {
    pub program: Option<String>,
    pub args: Vec<String>,
    pub port: u16,
    pub data: PathBuf,
}

const TICK: Duration = Duration::from_millis(50);
/// An output that was not there for this long is started; one that was connected survives a daemon's restart.
const GRACE: Duration = Duration::from_secs(1);
/// An output that ran this long counts as healthy: the waits start over.
const HEALTHY: Duration = Duration::from_secs(30);
/// What an output gets to leave by itself after *Quit*, and how long the others get to hear it.
const LEAVE: Duration = Duration::from_secs(1);
const HEAR: Duration = Duration::from_millis(200);

/// The wait before the start that follows the `stops`th stop in a row: none, then 1, 2, 4 … 30 s.
fn wait(stops: u32) -> Duration {
    match stops {
        0 | 1 => Duration::ZERO,
        n => Duration::from_secs((1u64 << (n - 2).min(5)).min(30)),
    }
}

struct Watch {
    spec: Spec,
    events: SyncSender<Event>,
    outputs: usize,
    /// Since when no output is connected.
    alone: Instant,
    /// An output was connected or started before.
    seen: bool,
    child: Option<(Child, Instant)>,
    stops: u32,
    ready_at: Instant,
    /// The last output was started by us and has stopped: no need for the grace.
    stopped: bool,
    keeps: bool,
    cannot: Option<String>,
    quit: Option<Instant>,
}

/// Starts the thread; its answer to *Quit* is `Event::Done`.
pub fn start(spec: Spec, events: SyncSender<Event>) -> io::Result<Sender<Tell>> {
    let (tx, rx) = channel();
    let now = Instant::now();
    let watch = Watch {
        spec,
        events,
        outputs: 0,
        alone: now,
        seen: false,
        child: None,
        stops: 0,
        ready_at: now,
        stopped: false,
        keeps: false,
        cannot: None,
        quit: None,
    };
    std::thread::Builder::new()
        .name("watch".into())
        .spawn(move || watch.run(&rx))?;
    Ok(tx)
}

impl Watch {
    fn run(mut self, rx: &Receiver<Tell>) {
        loop {
            match rx.recv_timeout(TICK) {
                Ok(tell) => self.hear(tell, Instant::now()),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if self.step(Instant::now()) {
                let _ = self.events.send(Event::Done);
                return;
            }
        }
    }

    fn hear(&mut self, tell: Tell, now: Instant) {
        match tell {
            Tell::Outputs(n) => {
                if n > 0 {
                    self.seen = true;
                } else if self.outputs > 0 {
                    self.alone = now;
                }
                self.outputs = n;
            }
            Tell::Quit => {
                self.quit.get_or_insert(now);
            }
        }
    }

    /// One look at the child and at what is to do; `true` when *Quit* is done.
    fn step(&mut self, now: Instant) -> bool {
        self.reap(now);
        match self.quit {
            Some(at) => self.leave(now, at),
            None => {
                self.start(now);
                false
            }
        }
    }

    fn notify(&self, notice: Notice) {
        let _ = self.events.send(Event::Watch(notice));
    }

    fn set_keeps(&mut self, keeps: bool) {
        if self.keeps != keeps {
            self.keeps = keeps;
            self.notify(Notice::Keeps(keeps));
        }
    }

    fn reap(&mut self, now: Instant) {
        let Some((child, since)) = self.child.as_mut() else {
            return;
        };
        let ran = now.saturating_duration_since(*since);
        match child.try_wait() {
            Ok(None) => {
                if ran >= HEALTHY && self.stops > 0 {
                    self.stops = 0;
                    self.set_keeps(false);
                }
                return;
            }
            Ok(Some(status)) => log(format_args!("the output stopped: {status}")),
            Err(e) => log(format_args!("the output cannot be watched: {e}")),
        }
        self.child = None;
        self.stopped = true;
        if ran >= HEALTHY {
            self.stops = 0;
        }
        self.stops += 1;
        self.ready_at = now + wait(self.stops);
        self.set_keeps(self.stops >= 3);
    }

    fn start(&mut self, now: Instant) {
        let Some(program) = self.spec.program.clone() else {
            return;
        };
        let waiting = now < self.ready_at
            || (!self.stopped && now.saturating_duration_since(self.alone) < GRACE);
        if self.child.is_some() || self.outputs > 0 || waiting {
            return;
        }
        match self.spawn(&program) {
            Ok(child) => {
                log(format_args!("the output runs as process {}", child.id()));
                if self.seen {
                    self.notify(Notice::Restarted);
                }
                // Starts that failed are not stops: the count does not carry past one that works.
                if self.cannot.take().is_some() {
                    self.notify(Notice::Cannot(None));
                    self.stops = 0;
                    self.set_keeps(false);
                }
                (self.seen, self.stopped) = (true, false);
                self.child = Some((child, now));
            }
            Err(e) => {
                log(format_args!("{program}: {e}"));
                let line = if e.kind() == ErrorKind::NotFound {
                    format!("The output cannot be started: “{program}” does not exist.")
                } else {
                    format!("The output cannot be started: “{program}” cannot be run.")
                };
                if self.cannot.as_ref() != Some(&line) {
                    self.cannot = Some(line.clone());
                    self.notify(Notice::Cannot(Some(line)));
                }
                self.stopped = true;
                self.stops += 1;
                self.ready_at = now + wait(self.stops);
            }
        }
    }

    /// Its own process group, so the output outlives the daemon and a Ctrl-C of the daemon's terminal.
    #[cfg(unix)]
    fn own_group(command: &mut Command) {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }

    #[cfg(not(unix))]
    fn own_group(_: &mut Command) {}

    /// Its words go to `output.log` in the data folder, or nowhere when that cannot be.
    fn words(&self) -> (Stdio, Stdio) {
        let file = std::fs::create_dir_all(&self.spec.data)
            .and_then(|()| {
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(self.spec.data.join("output.log"))
            })
            .and_then(|file| Ok((file.try_clone()?, file)));
        match file {
            Ok((a, b)) => (a.into(), b.into()),
            Err(e) => {
                log(format_args!("no output.log: {e}"));
                (Stdio::null(), Stdio::null())
            }
        }
    }

    fn spawn(&self, program: &str) -> io::Result<Child> {
        let (out, err) = self.words();
        let mut command = Command::new(program);
        command
            .args(["live", "--port"])
            .arg(self.spec.port.to_string())
            .args(&self.spec.args)
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err);
        // So the output can bring the daemon back (ENG-06): how it was started.
        match std::env::current_exe() {
            Ok(exe) => {
                command.arg("--daemon").arg(exe);
                for word in std::env::args_os().skip(1) {
                    command.arg("--daemon-arg").arg(word);
                }
            }
            Err(e) => log(format!("The daemon cannot name itself to the output: {e}")),
        }
        Self::own_group(&mut command);
        command.spawn()
    }

    /// After *Quit*: the child had its second to go by itself, then it is stopped, and the log says so.
    /// `true` when all is done.
    fn leave(&mut self, now: Instant, at: Instant) -> bool {
        let late = now.saturating_duration_since(at);
        if let Some((child, _)) = self.child.as_mut() {
            if late < LEAVE {
                return false;
            }
            match child.kill() {
                Ok(()) => log(format_args!(
                    "the output did not leave within a second and was stopped"
                )),
                Err(e) => log(format_args!("the output cannot be stopped: {e}")),
            }
            let _ = child.wait();
            self.child = None;
        }
        late >= HEAR
    }
}
