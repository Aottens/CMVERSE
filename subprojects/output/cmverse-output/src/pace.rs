//! The pace of the refreshes: when to wake, and which frame of a video is due (ENG-03, MED-06, OUT-05).

/// The frame that is due at refresh `ticks`. Both rates are nominal whole numbers: 59.94 is 60, so a clip of 60 on a
/// display of 59.94 does not skip a frame every 17 seconds.
pub fn due(ticks: u64, fps: f64, rate: f64) -> u64 {
    let (fps, rate) = (fps.round() as u128, (rate.round() as u128).max(1));
    (u128::from(ticks) * fps / rate) as u64
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refresh {
    /// When the display shows it, on the clock of `Glass::now`.
    pub target: f64,
    /// How many refreshes there were since the first.
    pub ticks: u64,
}

/// Follows the display's own clock, not ours: the phase comes from the last picture known to be shown.
pub struct Clock {
    pub rate: f64,
    /// How long before the refresh to wake up, when somebody asked; otherwise half a refresh, 8 ms at most.
    pub lead: Option<f64>,
    last: Option<f64>,
    ticks: u64,
    origin: f64,
}

impl Clock {
    pub fn new(rate: f64, now: f64) -> Clock {
        Clock {
            rate,
            lead: None,
            last: None,
            ticks: 0,
            origin: now,
        }
    }

    /// Follows the rate, which changes with the display.
    pub fn lead(&self) -> f64 {
        self.lead.unwrap_or_else(|| (0.5 / self.rate).min(0.008))
    }

    /// The next refresh that can still be made in time. One that was missed is counted, never caught up.
    pub fn next(&mut self, now: f64, last_shown: Option<f64>) -> Refresh {
        let step = 1.0 / self.rate;
        let mut target = self.last.unwrap_or(self.origin) + step;
        if let Some(shown) = last_shown {
            target = shown + ((target - shown) / step).round() * step;
        }
        while target - self.lead() < now {
            target += step;
        }
        if let Some(last) = self.last {
            self.ticks += ((target - last) / step).round().max(0.0) as u64;
        }
        self.last = Some(target);
        Refresh {
            target,
            ticks: self.ticks,
        }
    }

    pub fn wake(&self, refresh: &Refresh) -> f64 {
        refresh.target - self.lead()
    }
}
