//! The windows: one per output, on exactly the display's frame, in front of everything, never taking the keyboard
//! (OUT-01, OUT-03). They follow the displays when these change, and a window whose display is gone goes off the
//! screen: its picture may never move to another display.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use block2::RcBlock;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy,
    NSApplicationDidChangeScreenParametersNotification, NSBackingStoreType, NSColor, NSEvent,
    NSEventMask, NSFloatingWindowLevel, NSPanel, NSScreen, NSWindow, NSWindowAnimationBehavior,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_foundation::{CFArray, CFRetained, CGPoint, CGSize};
use objc2_core_graphics::{
    kCGColorSpaceSRGB, CGAssociateMouseAndMouseCursorPosition, CGColorSpace, CGDisplayBounds,
    CGDisplayMirrorsDisplay, CGEvent, CGShieldingWindowLevel, CGWarpMouseCursorPosition,
    CGWindowLevelForKey, CGWindowLevelKey, CGWindowListCopyWindowInfo, CGWindowListOption,
};
use objc2_foundation::{
    MainThreadMarker, NSArray, NSDictionary, NSNotification, NSNotificationCenter, NSNumber,
    NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSTimer,
};
use objc2_metal::{MTLDevice, MTLPixelFormat};
use objc2_quartz_core::CAMetalLayer;

use super::glass::SystemGlass;
use super::{every_display, online_ids, screen_number};
use crate::display::{
    follow, identities_now, keep_names, place, pointer_home, resolve, settle, Display, Identity,
    Places, Seen, Spot, Wanted,
};
use crate::feed::Order;
use crate::gpu::{Area, Gpu};
use crate::measure::Over;
use crate::system::Cover;

struct Win {
    /// What a `Request::Close` names; 0 for a window the stage opened itself.
    id: u64,
    window: Retained<NSWindow>,
    layer: Retained<CAMetalLayer>,
    /// The place of its display in the list of those seen, and the identity it was opened on.
    spot: Spot,
    /// The display its output asks for; none for *Identify*, the default output and what the stage opened itself.
    wanted: Option<Identity>,
    cover: Cover,
    orders: Sender<Order>,
    handle: u32,
    size: (u32, u32),
    rate: f64,
    gone: bool,
}

/// What it takes to make a window.
struct Maker {
    mtm: MainThreadMarker,
    gpu: Arc<Gpu>,
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    srgb: Option<CFRetained<CGColorSpace>>,
}

/// Something asked of the stage from another thread, which it does on the main one (a window is made nowhere else).
pub enum Request {
    /// A window on the display this wants, found on the main thread; it sends back what it needs to be fed.
    Open {
        wanted: Wanted,
        orders: Sender<Order>,
        /// *Identify* (OUT-02): the window covers the middle of the display, whatever the display is.
        identify: bool,
        reply: Sender<Result<Opened, String>>,
    },
    Close(u64),
    /// The displays all outputs ask for.
    Asked(Vec<Identity>),
}

/// A window that was opened: its number for `Close`, the glass to feed it and its display's rate.
pub struct Opened {
    pub id: u64,
    pub glass: SystemGlass,
    pub rate: f64,
    /// For the line "Using display …".
    pub number: usize,
    pub name: String,
    pub cover: Cover,
}

/// The way to the stage from other threads. Opening is a setup step, which the stage does within 100 ms.
#[derive(Clone)]
pub struct Requests(Sender<Request>, Arc<Mutex<Seen>>);

impl Requests {
    pub fn open(&self, wanted: Wanted, orders: Sender<Order>) -> Result<Opened, String> {
        self.ask(wanted, orders, false)
    }

    /// A window over the middle of the display `wanted` names, for *Identify*; the main display is allowed.
    pub fn identify(&self, wanted: Wanted, orders: Sender<Order>) -> Result<Opened, String> {
        self.ask(wanted, orders, true)
    }

    fn ask(&self, wanted: Wanted, orders: Sender<Order>, identify: bool) -> Result<Opened, String> {
        let (reply, answer) = channel();
        let asked = Request::Open {
            wanted,
            orders,
            identify,
            reply,
        };
        let gone = || "The windows of this program are gone.".to_string();
        self.0.send(asked).map_err(|_| gone())?;
        // A window that comes after this is closed again by the stage: nobody is there to take it.
        answer
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| "The window could not be opened in time.".to_string())?
    }

    pub fn close(&self, id: u64) {
        let _ = self.0.send(Request::Close(id));
    }

    pub fn asked(&self, displays: Vec<Identity>) {
        let _ = self.0.send(Request::Asked(displays));
    }

    /// Every display as the stage saw it last; none when the lock is poisoned.
    pub fn displays(&self) -> Vec<Display> {
        self.1
            .lock()
            .map(|s| s.displays.clone())
            .unwrap_or_default()
    }

    /// The name of the display of window `id`, while that display is gone.
    pub fn gone(&self, id: u64) -> Option<String> {
        self.1.lock().ok()?.gone.get(&id).cloned()
    }

    /// The identity of the display window `id` is on now.
    pub fn display(&self, id: u64) -> Option<String> {
        self.1.lock().ok()?.on.get(&id).cloned()
    }
}

struct Inner {
    mtm: MainThreadMarker,
    maker: Maker,
    requests: Receiver<Request>,
    next: u64,
    wins: Vec<Win>,
    places: Places,
    over: Arc<Mutex<Over>>,
    seen: Arc<Mutex<Seen>>,
    say: Sender<String>,
    named: BTreeSet<String>,
    pointer_seen: bool,
    /// The system could not say everything; ask again at the next second.
    again: bool,
}

/// The windows and what keeps them right. Lives on the main thread.
pub struct Stage {
    app: Retained<NSApplication>,
    inner: Rc<RefCell<Inner>>,
    over: Arc<Mutex<Over>>,
    seen: Arc<Mutex<Seen>>,
    _observer: Retained<ProtocolObject<dyn NSObjectProtocol>>,
    _timer: Retained<NSTimer>,
    _requests_timer: Retained<NSTimer>,
    requests: Sender<Request>,
    _monitor: Option<Retained<AnyObject>>,
}

/// Runs `job` on what the stage knows, unless that is busy already, and never lets a panic into AppKit.
fn on(inner: &Rc<RefCell<Inner>>, job: impl FnOnce(&mut Inner)) {
    if let Ok(mut inner) = inner.try_borrow_mut() {
        let _ = catch_unwind(AssertUnwindSafe(|| job(&mut inner)));
    }
}

/// The frame of a display in the system's coordinates (from the bottom left), and its scale.
fn frame_of(mtm: MainThreadMarker, handle: u32, cover: Cover) -> Option<(NSRect, f64)> {
    let screens = NSScreen::screens(mtm);
    let screen = screens.iter().find(|s| screen_number(s) == Some(handle))?;
    let f = screen.frame();
    let frame = match cover {
        Cover::All => f,
        // The content at the right, above the GO block of an app that fills the display. It can be dragged larger.
        Cover::Window => {
            let v = screen.visibleFrame();
            NSRect::new(
                NSPoint::new(v.origin.x + v.size.width - 372.0, v.origin.y + 190.0),
                NSSize::new(352.0, 198.0),
            )
        }
        Cover::Middle => NSRect::new(
            NSPoint::new(
                f.origin.x + f.size.width / 3.0,
                f.origin.y + f.size.height / 3.0,
            ),
            NSSize::new(f.size.width / 3.0, f.size.height / 3.0),
        ),
    };
    Some((frame, screen.backingScaleFactor()))
}

/// The trial window: a panel that never takes the keyboard from the app, floating beside it, 16:9, with no close button.
fn trial_panel(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSWindow> {
    // SAFETY: a panel made and used on the main thread only; the arguments are those of NSWindow's own initializer.
    let panel: Retained<NSPanel> = unsafe {
        msg_send![
            mtm.alloc::<NSPanel>(),
            initWithContentRect: frame,
            styleMask: NSWindowStyleMask::Titled
                | NSWindowStyleMask::Resizable
                | NSWindowStyleMask::NonactivatingPanel,
            backing: NSBackingStoreType::Buffered,
            defer: false
        ]
    };
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setHidesOnDeactivate(false);
    panel.setLevel(NSFloatingWindowLevel);
    panel.setTitle(&NSString::from_str("CMVERSE trial, not a real output"));
    panel.setContentAspectRatio(NSSize::new(16.0, 9.0));
    Retained::into_super(panel)
}

fn pixels(d: &Display, cover: Cover) -> (u32, u32) {
    match cover {
        Cover::All => (d.width, d.height),
        Cover::Window => (1920, 1080),
        Cover::Middle => (d.width / 3, d.height / 3),
    }
}

fn area(r: objc2_core_foundation::CGRect) -> Area {
    Area {
        x: r.origin.x as f32,
        y: r.origin.y as f32,
        w: r.size.width as f32,
        h: r.size.height as f32,
    }
}

fn tune(layer: &CAMetalLayer, (width, height): (u32, u32), scale: f64) {
    layer.setDrawableSize(CGSize::new(f64::from(width), f64::from(height)));
    layer.setContentsScale(scale);
}

/// A window on the display `d`, covering it as `cover` says, and the glass that feeds it.
fn make_window(
    maker: &Maker,
    d: &Display,
    spot: Spot,
    cover: Cover,
    orders: Sender<Order>,
) -> Result<(Win, SystemGlass), String> {
    let mtm = maker.mtm;
    let (frame, scale) = frame_of(mtm, d.handle, cover)
        .ok_or_else(|| format!("The system has no screen for “{}”.", d.name))?;
    let size = pixels(d, cover);
    let window = if cover == Cover::Window {
        trial_panel(mtm, frame)
    } else {
        // SAFETY: a window made and used on the main thread only.
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                mtm.alloc(),
                frame,
                NSWindowStyleMask::Borderless,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        window.setLevel(CGShieldingWindowLevel() as isize);
        window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        window.setHasShadow(false);
        window.setIgnoresMouseEvents(true);
        window.setFrame_display(frame, false);
        window
    };
    // SAFETY: the window is held by `Win`, not by the system.
    unsafe { window.setReleasedWhenClosed(false) };
    window.setOpaque(true);
    window.setBackgroundColor(Some(&NSColor::blackColor()));
    window.setAnimationBehavior(NSWindowAnimationBehavior::None);
    let layer = CAMetalLayer::new();
    layer.setDevice(Some(&maker.device));
    layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
    layer.setFramebufferOnly(true);
    layer.setOpaque(true);
    layer.setColorspace(maker.srgb.as_deref());
    layer.setMaximumDrawableCount(3);
    layer.setDisplaySyncEnabled(true);
    tune(&layer, size, scale);
    let view = window.contentView().ok_or("The window has no view.")?;
    // The layer first, then the view asks for layers: the view hosts this one and does not make its own.
    view.setLayer(Some(&layer));
    view.setWantsLayer(true);
    window.orderFrontRegardless();
    let glass = SystemGlass::new(maker.gpu.clone(), layer.clone());
    let win = Win {
        id: 0,
        window,
        layer,
        spot,
        wanted: None,
        cover,
        orders,
        handle: d.handle,
        size,
        rate: d.rate,
        gone: false,
    };
    Ok((win, glass))
}

/// What was asked of the stage since the last look: windows opened and closed.
fn serve(s: &mut Inner) {
    while let Ok(request) = s.requests.try_recv() {
        match request {
            Request::Open {
                wanted,
                orders,
                identify,
                reply,
            } => {
                let made = open_one(s, &wanted, orders, identify);
                let id = made.as_ref().ok().map(|o| o.id);
                if reply.send(made).is_err() {
                    // Nobody waits for it any more.
                    id.into_iter().for_each(|id| close_one(s, id));
                }
            }
            Request::Close(id) => close_one(s, id),
            Request::Asked(displays) => s.places.asked(displays),
        }
    }
}

/// Every display now, a mirror under the name it had before.
fn displays_now(s: &mut Inner) -> Result<Vec<Display>, String> {
    let mut now = every_display()?;
    keep_names(&s.places.saved, &mut s.places.names, &mut now);
    Ok(now)
}

fn open_one(
    s: &mut Inner,
    wanted: &Wanted,
    orders: Sender<Order>,
    identify: bool,
) -> Result<Opened, String> {
    let now = displays_now(s)?;
    // *Identify* asks for the very display it names, and takes nothing an output left.
    let (at, cover, spot) = if identify {
        let p = &mut s.places;
        let (at, _) = resolve(&now, wanted, &[], &p.saved, &p.names)?;
        let d = now.get(at).ok_or("There is no such display.")?;
        let spot = place(&mut p.saved, &mut p.names, &now, d);
        (at, Cover::Middle, spot)
    } else {
        s.places.open(&now, wanted)?
    };
    let d = now.get(at).ok_or("There is no such display.")?;
    let (mut win, glass) = make_window(&s.maker, d, spot, cover, orders)?;
    if !identify {
        win.wanted = wanted.display.as_ref().and_then(|d| d.parse().ok());
    }
    s.next += 1;
    win.id = s.next;
    let opened = Opened {
        id: win.id,
        glass,
        rate: d.rate,
        number: at + 1,
        name: d.name.clone(),
        cover,
    };
    if let Ok(mut seen) = s.seen.lock() {
        seen.displays = now.clone();
        seen.on.insert(win.id, d.id.to_string());
    }
    s.wins.push(win);
    Ok(opened)
}

fn close_one(s: &mut Inner, id: u64) {
    if let Some(at) = s.wins.iter().position(|w| w.id == id) {
        let w = s.wins.remove(at);
        if let Ok(mut seen) = s.seen.lock() {
            seen.gone.remove(&id);
            seen.on.remove(&id);
        }
        w.window.orderOut(None);
        w.window.close();
        s.places.close(w.wanted, w.spot);
    }
}

impl Stage {
    pub fn open(
        gpu: &Arc<Gpu>,
        all: &[Display],
        on_displays: Vec<(usize, Cover, Sender<Order>)>,
        say: Sender<String>,
    ) -> Result<(Stage, Vec<SystemGlass>), String> {
        let mtm = MainThreadMarker::new()
            .ok_or("The windows can only be opened from the main thread.")?;
        let app = NSApplication::sharedApplication(mtm);
        // No dock icon, no menu, and never in front of the operator's keyboard.
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        // SAFETY: the device is wgpu's own, and the layer is told to use that one.
        let device = unsafe { gpu.device.as_hal::<wgpu::hal::api::Metal>() }
            .ok_or("The graphics card is not the one this system expects.")?
            .raw_device()
            .clone();
        let srgb = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }));
        let maker = Maker {
            mtm,
            gpu: gpu.clone(),
            device,
            srgb,
        };
        // Without windows to begin with, they come later by `Requests`, and the pointer is watched for them.
        let later = on_displays.is_empty();
        let (mut wins, mut glasses) = (Vec::new(), Vec::new());
        for (saved, cover, orders) in on_displays {
            let d = all.get(saved).ok_or("There is no such display.")?;
            let spot = Spot {
                saved,
                opened: d.id.clone(),
            };
            let (win, glass) = make_window(&maker, d, spot, cover, orders)?;
            glasses.push(glass);
            wins.push(win);
        }
        let over = Arc::new(Mutex::new(Over::default()));
        let seen = Arc::new(Mutex::new(Seen {
            displays: all.to_vec(),
            ..Seen::default()
        }));
        let (asked, requests) = channel();
        let inner = Rc::new(RefCell::new(Inner {
            mtm,
            maker,
            requests,
            next: 0,
            wins,
            places: Places::new(all),
            over: over.clone(),
            seen: seen.clone(),
            say,
            named: BTreeSet::new(),
            pointer_seen: false,
            again: false,
        }));
        let changed = {
            let inner = inner.clone();
            RcBlock::new(move |_: NonNull<NSNotification>| on(&inner, screens_changed))
        };
        // SAFETY: no queue, so the block runs on the thread that posts, which is the main one; it is kept as long as
        // the observer.
        let observer = unsafe {
            NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
                Some(NSApplicationDidChangeScreenParametersNotification),
                None,
                None,
                &changed,
            )
        };
        let every_second = {
            let inner = inner.clone();
            RcBlock::new(move |_: NonNull<NSTimer>| {
                on(&inner, |s| {
                    if s.again {
                        screens_changed(s);
                    }
                    keep_pointer_away(s);
                    look_over(s);
                })
            })
        };
        // SAFETY: the block runs on the main run loop, where this timer is scheduled.
        let timer = unsafe {
            NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0, true, &every_second)
        };
        let every_tenth = {
            let inner = inner.clone();
            RcBlock::new(move |_: NonNull<NSTimer>| on(&inner, serve))
        };
        // SAFETY: as above.
        let requests_timer = unsafe {
            NSTimer::scheduledTimerWithTimeInterval_repeats_block(0.1, true, &every_tenth)
        };
        let moved = {
            let inner = inner.clone();
            RcBlock::new(move |_: NonNull<NSEvent>| on(&inner, keep_pointer_away))
        };
        let monitor = inner
            .borrow()
            .wins
            .iter()
            .any(|w| w.cover == Cover::All)
            .max(later)
            .then(|| {
                NSEvent::addGlobalMonitorForEventsMatchingMask_handler(
                    NSEventMask::MouseMoved
                        | NSEventMask::LeftMouseDragged
                        | NSEventMask::RightMouseDragged
                        | NSEventMask::OtherMouseDragged,
                    &moved,
                )
            })
            .flatten();
        on(&inner, keep_pointer_away);
        Ok((
            Stage {
                app,
                inner,
                over,
                seen,
                _observer: observer,
                _timer: timer,
                _requests_timer: requests_timer,
                requests: asked,
                _monitor: monitor,
            },
            glasses,
        ))
    }

    /// The way to open and close windows from other threads.
    pub fn requests(&self) -> Requests {
        Requests(self.requests.clone(), self.seen.clone())
    }

    pub fn over(&self) -> Arc<Mutex<Over>> {
        self.over.clone()
    }

    /// The main run loop: everything above happens in it.
    pub fn run(self) -> ! {
        let _keep = &self.inner;
        self.app.run();
        std::process::exit(0)
    }
}

/// The displays changed: every window follows its own display, or goes off the screen when that is gone.
fn screens_changed(s: &mut Inner) {
    // The windows stay as they are when the system cannot list the displays: asking again is better than a guess.
    let Ok(now) = displays_now(s) else {
        s.again = true;
        return;
    };
    let spots = s.wins.iter_mut().map(|w| &mut w.spot);
    settle(&mut s.places.saved, &mut s.places.names, spots, &now);
    let (found, unread) = follow(&s.places.saved, &now);
    s.again = unread;
    let mut away = HashMap::new();
    for w in &mut s.wins {
        let display = found
            .get(w.spot.saved)
            .copied()
            .flatten()
            .and_then(|i| now.get(i));
        let name = s
            .places
            .names
            .get(w.spot.saved)
            .cloned()
            .unwrap_or_default();
        match display.and_then(|d| Some((d, frame_of(s.mtm, d.handle, w.cover)?))) {
            Some((d, (frame, scale))) => {
                w.handle = d.handle;
                // A trial window stays where the operator put it.
                if w.cover != Cover::Window {
                    w.window.setFrame_display(frame, true);
                }
                // A size or a rate the system does not say yet is not taken over.
                let size = pixels(d, w.cover);
                if d.width > 0 && d.height > 0 && size != w.size {
                    w.size = size;
                    tune(&w.layer, size, scale);
                }
                w.window.orderFrontRegardless();
                if d.rate > 0.0 && (d.rate - w.rate).abs() > f64::EPSILON {
                    w.rate = d.rate;
                    let _ = w.orders.send(Order::Rate(d.rate));
                }
                if std::mem::take(&mut w.gone) {
                    let _ = s
                        .say
                        .send(format!("The display “{name}” is back. Its output goes on."));
                }
            }
            None => {
                // Found but without a frame: not there yet, so ask again.
                s.again |= display.is_some();
                w.window.orderOut(None);
                away.insert(w.id, name.clone());
                if !std::mem::replace(&mut w.gone, true) {
                    let _ = s.say.send(format!(
                        "The display “{name}” is gone. Its output waits until it is back."
                    ));
                }
            }
        }
    }
    let ids = identities_now(&s.places.saved, &now);
    let on = s
        .wins
        .iter()
        .filter_map(|w| Some((w.id, ids.get(w.spot.saved)?.to_string())))
        .collect();
    if let Ok(mut seen) = s.seen.lock() {
        seen.displays = now;
        seen.gone = away;
        seen.on = on;
    }
}

/// The pointer goes to the nearest other display when it is on an output (OUT-03).
fn keep_pointer_away(s: &mut Inner) {
    let outputs: Vec<(u32, Area)> = s
        .wins
        .iter()
        .filter(|w| w.cover == Cover::All && !w.gone)
        .map(|w| (w.handle, area(CGDisplayBounds(w.handle))))
        .collect();
    let Some(event) = CGEvent::new(None) else {
        return;
    };
    let at = CGEvent::location(Some(&event));
    let others: Vec<Area> = online_ids()
        .unwrap_or_default()
        .into_iter()
        .filter(|&id| CGDisplayMirrorsDisplay(id) == 0 && !outputs.iter().any(|o| o.0 == id))
        .map(|id| area(CGDisplayBounds(id)))
        .collect();
    let outputs: Vec<Area> = outputs.into_iter().map(|o| o.1).collect();
    // Counted also when there is no other display to send it to.
    s.pointer_seen |= outputs.iter().any(|o| o.holds((at.x, at.y)));
    if let Some((x, y)) = pointer_home((at.x, at.y), &outputs, &others) {
        CGWarpMouseCursorPosition(CGPoint::new(x, y));
        CGAssociateMouseAndMouseCursorPosition(true);
    }
}

fn number(d: &NSDictionary<NSString, AnyObject>, key: &str) -> Option<f64> {
    let value = d.objectForKey(&NSString::from_str(key))?;
    Some(value.downcast::<NSNumber>().ok()?.doubleValue())
}

/// Which windows lie over an output, by the program that owns them (OUT-03). The pointer is one of them, and is left
/// out here: it is counted by what `keep_pointer_away` did.
fn look_over(s: &mut Inner) {
    let cursor = CGWindowLevelForKey(CGWindowLevelKey::CursorWindowLevelKey);
    let mut names = BTreeSet::new();
    for w in s.wins.iter().filter(|w| w.cover == Cover::All && !w.gone) {
        let shown = area(CGDisplayBounds(w.handle));
        let Some(list) = CGWindowListCopyWindowInfo(
            CGWindowListOption::OptionOnScreenAboveWindow,
            w.window.windowNumber() as u32,
        ) else {
            continue;
        };
        // SAFETY: a CFArray of CFDictionary is an NSArray of NSDictionary, toll-free.
        let list: &NSArray<NSDictionary<NSString, AnyObject>> = unsafe {
            &*(&*list as *const CFArray).cast::<NSArray<NSDictionary<NSString, AnyObject>>>()
        };
        for entry in list.iter() {
            let (Some(alpha), Some(layer), Some(pid)) = (
                number(&entry, "kCGWindowAlpha"),
                number(&entry, "kCGWindowLayer"),
                number(&entry, "kCGWindowOwnerPID"),
            ) else {
                continue;
            };
            let Some(bounds) = entry
                .objectForKey(&NSString::from_str("kCGWindowBounds"))
                .and_then(|b| b.downcast::<NSDictionary>().ok())
                // SAFETY: the keys of a window's bounds are strings, and the values numbers.
                .map(|b| unsafe {
                    Retained::cast_unchecked::<NSDictionary<NSString, AnyObject>>(b)
                })
            else {
                continue;
            };
            let (Some(x), Some(y), Some(w), Some(h)) = (
                number(&bounds, "X"),
                number(&bounds, "Y"),
                number(&bounds, "Width"),
                number(&bounds, "Height"),
            ) else {
                continue;
            };
            let overlaps = x < f64::from(shown.x + shown.w)
                && x + w > f64::from(shown.x)
                && y < f64::from(shown.y + shown.h)
                && y + h > f64::from(shown.y);
            if !overlaps
                || alpha == 0.0
                || layer as i32 == cursor
                || pid as u32 == std::process::id()
            {
                continue;
            }
            let Some(owner) = entry.objectForKey(&NSString::from_str("kCGWindowOwnerName")) else {
                continue;
            };
            let Ok(owner) = owner.downcast::<NSString>() else {
                continue;
            };
            names.insert(owner.to_string());
        }
    }
    for name in &names {
        if s.named.insert(name.clone()) {
            let _ = s
                .say
                .send(format!("“{name}” lies over the picture on an output."));
        }
    }
    let names: Vec<String> = names.into_iter().collect();
    if let Ok(mut over) = s.over.lock() {
        over.look(&names, std::mem::take(&mut s.pointer_seen));
    }
}
