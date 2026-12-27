//! A system without a piece of its own yet: everything says so in words, nothing is shown.

use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use crate::display::{Display, Identity, Wanted};
use crate::feed::{Glass, Order, Video};
use crate::gpu::Gpu;
use crate::measure::Over;

use super::Cover;

const NO: &str = "CMVERSE cannot put pictures on a display of this system yet.";

pub fn displays() -> Result<Vec<Display>, String> {
    Err(NO.into())
}

pub fn video(_path: &Path, _gpu: &Arc<Gpu>, _say: Sender<String>) -> Result<Video, String> {
    Err(NO.into())
}

/// Seconds since a second before the first call: a clock that only goes on, and never says 0, which is "never" to
/// whoever reads a time (`Row`: `asked` 0 is no Go). The first call may well be the first scenes (ENG-03).
pub fn now() -> f64 {
    static FIRST: OnceLock<Instant> = OnceLock::new();
    1.0 + FIRST.get_or_init(Instant::now).elapsed().as_secs_f64()
}

pub struct Awake;

pub fn stay_awake() -> Awake {
    Awake
}

pub fn separate_spaces() -> Option<bool> {
    None
}

pub fn feed_thread(_rate: f64) {}

/// No process groups here yet.
pub fn own_group(_command: &mut std::process::Command) {}

/// Never made, so it never has to do anything.
pub enum SystemGlass {}

impl Glass for SystemGlass {
    fn now(&self) -> f64 {
        match *self {}
    }
    fn wait_until(&mut self, _: f64) {
        match *self {}
    }
    fn next(&mut self) -> Option<wgpu::Texture> {
        match *self {}
    }
    fn show(&mut self, _: u64) {
        match *self {}
    }
    fn shown(&mut self) -> Option<(u64, f64)> {
        match *self {}
    }
}

pub enum Stage {}

impl Stage {
    pub fn open(
        _gpu: &Arc<Gpu>,
        _all: &[Display],
        _on: Vec<(usize, Cover, Sender<Order>)>,
        _say: Sender<String>,
    ) -> Result<(Stage, Vec<SystemGlass>), String> {
        Err(NO.into())
    }

    pub fn requests(&self) -> Requests {
        match *self {}
    }

    pub fn over(&self) -> Arc<Mutex<Over>> {
        match *self {}
    }

    pub fn run(self) -> ! {
        match self {}
    }
}

/// What a window that was opened would have given back.
pub struct Opened {
    pub id: u64,
    pub glass: SystemGlass,
    pub rate: f64,
    pub number: usize,
    pub name: String,
    pub cover: Cover,
}

/// Asks for windows that cannot be made here. A value, unlike `Stage`: a call that gives an empty type is code that
/// never goes on, and the compiler of this system says so.
#[derive(Clone)]
pub struct Requests;

impl Requests {
    pub fn open(&self, _: Wanted, _: Sender<Order>) -> Result<Opened, String> {
        Err(NO.into())
    }

    pub fn identify(&self, _: Wanted, _: Sender<Order>) -> Result<Opened, String> {
        Err(NO.into())
    }

    pub fn close(&self, _: u64) {}

    pub fn asked(&self, _: Vec<Identity>) {}

    pub fn displays(&self) -> Vec<Display> {
        vec![]
    }

    pub fn gone(&self, _: u64) -> Option<String> {
        None
    }

    pub fn display(&self, _: u64) -> Option<String> {
        None
    }
}
