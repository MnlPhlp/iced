use crate::time::Duration;

/// How a window paces its redraws.
///
/// By default a window paces itself at its monitor's refresh interval
/// (`Limited(None)`): a window drawing a scene should not be held to every
/// other refresh by a compositor's frame callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pacing {
    /// Each redraw waits for the compositor to ask for the next frame (the
    /// frame callback, where the platform has one, e.g. Wayland).
    Compositor,

    /// The window does not wait for the compositor: it redraws at most once
    /// per interval, the monitor's refresh interval when `None` (no limit
    /// where the monitor's rate is unknown).
    ///
    /// A compositor that sends its frame callback only once it has shown
    /// the previous frame holds an app whose CPU and GPU work together take
    /// longer than a refresh to every other refresh, or worse.
    Limited(Option<Duration>),

    /// The window does not wait for the compositor and redraws as soon as
    /// it is asked to.
    Unlimited,
}

impl Default for Pacing {
    /// At the monitor's refresh interval, not waiting for the compositor.
    fn default() -> Self {
        Self::Limited(None)
    }
}
