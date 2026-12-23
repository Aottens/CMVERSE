//! The Mac: displays from Core Graphics, windows from AppKit, pictures through Metal. AppKit wants the main thread.

mod glass;
mod stage;
mod video;

pub use glass::SystemGlass;
pub use video::video;

/// Seconds on the clock of the display's own refreshes; the feed and whoever says Go count on this one.
pub fn now() -> f64 {
    objc2_quartz_core::CACurrentMediaTime()
}

pub use stage::{Opened, Requests, Stage};

/// The command gets a process group of its own, so what stops this program does not stop it.
pub fn own_group(command: &mut std::process::Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

use std::ptr::NonNull;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSApplication, NSScreen};
use objc2_core_foundation::{CFRetained, CFUUID};
use objc2_core_graphics::{
    CGDisplayBounds, CGDisplayCopyDisplayMode, CGDisplayMirrorsDisplay, CGDisplayMode,
    CGDisplayModelNumber, CGDisplaySerialNumber, CGDisplayVendorNumber, CGGetOnlineDisplayList,
    CGMainDisplayID,
};
use objc2_foundation::{
    MainThreadMarker, NSActivityOptions, NSNumber, NSObjectProtocol, NSProcessInfo, NSString,
};

use crate::display::{Display, Identity};

#[link(name = "ApplicationServices", kind = "framework")]
extern "C-unwind" {
    /// Follows the create rule: the caller releases what it returns.
    fn CGDisplayCreateUUIDFromDisplayID(display: u32) -> Option<NonNull<CFUUID>>;
}

/// The ids of every display that is on, mirrors too.
pub(super) fn online_ids() -> Result<Vec<u32>, String> {
    let mut ids = [0u32; 32];
    let mut count = 0u32;
    // SAFETY: the buffer holds 32 ids, which is what is said.
    let status = unsafe { CGGetOnlineDisplayList(32, ids.as_mut_ptr(), &mut count) };
    if status.0 != 0 {
        return Err("The system would not say which displays there are.".into());
    }
    Ok(ids.get(..count as usize).unwrap_or_default().to_vec())
}

/// Every display the system knows, mirrors too: main first, then by left, then by top. For a size or a rate the system
/// does not say there is 0: the stage still needs to know the others.
pub(super) fn every_display() -> Result<Vec<Display>, String> {
    let mtm =
        MainThreadMarker::new().ok_or("The displays can only be listed from the main thread.")?;
    let ids = online_ids()?;
    let screens = NSScreen::screens(mtm);
    let screen_of = |id: u32| screens.iter().find(|s| screen_number(s) == Some(id));
    let name_of = |n: usize, id: u32| match screen_of(id) {
        Some(s) => s.localizedName().to_string(),
        None => format!("Display {}", n + 1),
    };
    let mut found: Vec<(Display, u32, (f64, f64))> = Vec::new();
    for (n, &id) in ids.iter().enumerate() {
        let mode = CGDisplayCopyDisplayMode(id);
        let (width, height, mut rate) = match &mode {
            Some(m) => (
                CGDisplayMode::pixel_width(Some(m)),
                CGDisplayMode::pixel_height(Some(m)),
                CGDisplayMode::refresh_rate(Some(m)),
            ),
            None => (0, 0, 0.0),
        };
        if rate <= 0.0 {
            rate = screen_of(id).map_or(0.0, |s| s.maximumFramesPerSecond() as f64);
        }
        // SAFETY: the function follows the create rule, so the result is ours to release.
        let uuid = unsafe { CGDisplayCreateUUIDFromDisplayID(id) }
            .map(|u| unsafe { CFRetained::from_raw(u) })
            .and_then(|u| CFUUID::new_string(None, Some(&u)))
            .map_or_else(|| id.to_string(), |s| s.to_string());
        let bounds = CGDisplayBounds(id);
        let master = CGDisplayMirrorsDisplay(id);
        found.push((
            Display {
                id: Identity {
                    vendor: CGDisplayVendorNumber(id),
                    model: CGDisplayModelNumber(id),
                    serial: CGDisplaySerialNumber(id),
                    system: uuid,
                },
                name: name_of(n, id),
                width: width as u32,
                height: height as u32,
                rate: (rate * 100.0).round() / 100.0,
                main: id == CGMainDisplayID(),
                mirrors: (master != 0).then(|| {
                    ids.iter()
                        .position(|&i| i == master)
                        .map_or_else(|| "another display".to_string(), |p| name_of(p, master))
                }),
                handle: id,
            },
            id,
            (bounds.origin.x, bounds.origin.y),
        ));
    }
    found.sort_by(|a, b| {
        (!a.0.main, a.2 .0, a.2 .1)
            .partial_cmp(&(!b.0.main, b.2 .0, b.2 .1))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(found.into_iter().map(|f| f.0).collect())
}

/// Every display, or an error when one of them did not say how large it is or how fast.
pub fn displays() -> Result<Vec<Display>, String> {
    let all = every_display()?;
    match all.iter().position(Display::unread) {
        Some(n) => Err(format!(
            "The system did not say how large display {} is.",
            n + 1
        )),
        None => Ok(all),
    }
}

/// The number the system gives a screen, which is also its display id.
pub(super) fn screen_number(screen: &NSScreen) -> Option<u32> {
    let key = NSString::from_str("NSScreenNumber");
    let number = screen.deviceDescription().objectForKey(&key)?;
    Some(number.downcast::<NSNumber>().ok()?.unsignedIntValue())
}

/// Whether macOS's "Displays have separate Spaces" is on; `None` when it cannot be read (off the main thread).
/// NSScreen answers no until the program has its application object, so that is made first.
pub fn separate_spaces() -> Option<bool> {
    let mtm = MainThreadMarker::new()?;
    NSApplication::sharedApplication(mtm);
    Some(NSScreen::screensHaveSeparateSpaces(mtm))
}

/// The displays do not go to sleep while this lives.
pub struct Awake(Retained<ProtocolObject<dyn NSObjectProtocol>>);

pub fn stay_awake() -> Awake {
    let options = NSActivityOptions::IdleDisplaySleepDisabled
        | NSActivityOptions::UserInitiated
        | NSActivityOptions::LatencyCritical;
    let reason = NSString::from_str("CMVERSE shows a service");
    Awake(NSProcessInfo::processInfo().beginActivityWithOptions_reason(options, &reason))
}

// SAFETY: the token is only handed back to `endActivity`, which NSProcessInfo allows from any thread.
unsafe impl Send for Awake {}

impl Drop for Awake {
    fn drop(&mut self) {
        // SAFETY: the token is what `beginActivityWithOptions` gave.
        unsafe { NSProcessInfo::processInfo().endActivity(&self.0) }
    }
}

/// Called first on the feeding thread: the system is told it has to run every refresh, in time. When it refuses, the
/// thread is at least the most important of the program's.
// libc marks the mach calls as deprecated for a crate that is not on offer here.
#[allow(deprecated)]
pub fn feed_thread(rate: f64) {
    let mut base = libc::mach_timebase_info { numer: 0, denom: 0 };
    // SAFETY: plain calls into the kernel with values that live on this stack.
    let granted = unsafe {
        libc::mach_timebase_info(&mut base);
        let to_ticks = |seconds: f64| {
            (seconds * 1e9 * f64::from(base.denom) / f64::from(base.numer.max(1))) as u32
        };
        let period = 1.0 / rate.max(1.0);
        let mut policy = libc::thread_time_constraint_policy {
            period: to_ticks(period),
            computation: to_ticks(0.004f64.min(period / 3.0)),
            constraint: to_ticks(period / 2.0),
            preemptible: 1,
        };
        base.denom != 0
            && libc::thread_policy_set(
                libc::mach_thread_self(),
                libc::THREAD_TIME_CONSTRAINT_POLICY as _,
                (&mut policy as *mut libc::thread_time_constraint_policy).cast(),
                libc::THREAD_TIME_CONSTRAINT_POLICY_COUNT,
            ) == 0
    };
    if !granted {
        // SAFETY: sets the class of this thread only.
        unsafe {
            libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0)
        };
    }
}
