use crate::{Point, Vector};

use super::Button;

/// A mouse event.
///
/// _**Note:** This type is largely incomplete! If you need to track
/// additional events, feel free to [open an issue] and share your use case!_
///
/// [open an issue]: https://github.com/iced-rs/iced/issues
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// The mouse cursor entered the window.
    CursorEntered,

    /// The mouse cursor left the window.
    CursorLeft,

    /// The mouse cursor was moved
    CursorMoved {
        /// The new position of the mouse cursor
        position: Point,
    },

    /// A mouse button was pressed.
    ButtonPressed(Button),

    /// A mouse button was released.
    ButtonReleased(Button),

    /// The mouse wheel was scrolled.
    WheelScrolled {
        /// The scroll movement.
        delta: ScrollDelta,
    },

    /// The mouse cursor was locked, as requested with [`Shell::lock_cursor`].
    ///
    /// While locked, the cursor is hidden and stays where it is; the mouse
    /// produces [`CursorMovedBy`] when moved. Widgets see it as
    /// [`Unavailable`], so that a click presses none of them.
    ///
    /// [`Shell::lock_cursor`]: crate::Shell::lock_cursor
    /// [`CursorMovedBy`]: Self::CursorMovedBy
    /// [`Unavailable`]: crate::mouse::Cursor::Unavailable
    CursorLocked,

    /// The mouse cursor could not be locked and stays free.
    ///
    /// ## Platform-specific
    ///
    /// - **X11:** Always the case.
    /// - **Wayland / Windows / macOS:** The case when the window has no focus.
    /// - **Web:** The case when the request does not follow a click or a key
    ///   press closely, or follows too soon after the user ended a lock,
    ///   or when the browser has no pointer lock.
    CursorLockRefused,

    /// The mouse cursor is not locked anymore: either a widget freed it with
    /// [`Shell::free_cursor`] or the lock ended from outside.
    ///
    /// A lock ends from outside when the window loses the focus and, on the Web,
    /// when the user presses `Esc`.
    ///
    /// [`Shell::free_cursor`]: crate::Shell::free_cursor
    CursorFreed,

    /// The mouse was moved while its cursor was locked.
    CursorMovedBy {
        /// How far the mouse was moved since the last event, in logical pixels;
        /// like the position of [`CursorMoved`].
        ///
        /// ## Platform-specific
        ///
        /// - **Wayland / Windows:** The movement is not accelerated. It may differ
        ///   from how far a free cursor would have moved.
        ///
        /// [`CursorMoved`]: Self::CursorMoved
        delta: Vector,
    },
}

/// A scroll movement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollDelta {
    /// A line-based scroll movement
    Lines {
        /// The number of horizontal lines scrolled
        x: f32,

        /// The number of vertical lines scrolled
        y: f32,
    },
    /// A pixel-based scroll movement
    Pixels {
        /// The number of horizontal pixels scrolled
        x: f32,
        /// The number of vertical pixels scrolled
        y: f32,
    },
}
