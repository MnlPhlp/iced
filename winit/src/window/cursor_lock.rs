//! Keep track of the lock of the mouse cursor in a window.
use crate::core::mouse::{Event, LockRequest};

/// The state of the cursor lock of a window.
///
/// Platforms answer a [`LockRequest`] with an [`Event`], sooner or later: a
/// browser grants a lock some time after the request. The state changes only
/// when the answer is [`heard`](Self::hear), right before widgets hear it; so
/// they never receive relative motion before [`Event::CursorLocked`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorLock {
    #[default]
    Free,
    Locking,
    Locked,
    Freeing,
}

/// What a window has to do to fulfill a [`LockRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Lock the cursor, and answer.
    Lock,
    /// Free the cursor, and answer.
    Free,
    /// The cursor is locked already, just answer.
    Confirm,
}

impl CursorLock {
    pub fn is_locked(self) -> bool {
        self == Self::Locked
    }

    /// Takes in a [`LockRequest`] and returns what must be done, if anything.
    pub fn request(&mut self, request: LockRequest) -> Option<Action> {
        match (request, *self) {
            (LockRequest::Lock, Self::Free | Self::Freeing) => {
                *self = Self::Locking;
                Some(Action::Lock)
            }
            (LockRequest::Lock, Self::Locked) => Some(Action::Confirm),
            (LockRequest::Free, Self::Locking | Self::Locked) => {
                *self = Self::Freeing;
                Some(Action::Free)
            }
            (LockRequest::Lock, Self::Locking)
            | (LockRequest::Free, Self::Free | Self::Freeing) => None,
        }
    }

    /// Takes in an answer of the platform.
    ///
    /// Returns [`Action::Free`] if the platform granted a lock that is not
    /// wanted anymore.
    pub fn hear(&mut self, event: &Event) -> Option<Action> {
        match (event, *self) {
            (Event::CursorLocked, Self::Locking) => *self = Self::Locked,
            (Event::CursorLocked, Self::Freeing) => return Some(Action::Free),
            (Event::CursorLockRefused, Self::Locking | Self::Freeing)
            | (Event::CursorFreed, Self::Locked | Self::Freeing) => *self = Self::Free,
            _ => {}
        }

        None
    }
}

/// The listeners that tell how a browser answers to pointer lock requests and
/// when it ends a lock.
#[cfg(target_arch = "wasm32")]
pub struct Listeners {
    document: web_sys::Document,
    on_change: Closure<dyn Fn()>,
    on_error: Closure<dyn Fn()>,
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, closure::Closure};

#[cfg(target_arch = "wasm32")]
impl Listeners {
    const CHANGE: &str = "pointerlockchange";
    const ERROR: &str = "pointerlockerror";

    /// Listens to the pointer lock of the given canvas.
    pub fn new(
        canvas: web_sys::HtmlCanvasElement,
        send: impl Fn(Event) + Clone + 'static,
    ) -> Option<Self> {
        use std::cell::Cell;

        let document = canvas.owner_document()?;

        let on_change = {
            let document = document.clone();
            let send = send.clone();
            let was_locked = Cell::new(false);

            Closure::<dyn Fn()>::new(move || {
                let is_locked = document
                    .pointer_lock_element()
                    .is_some_and(|element| element == **canvas);

                if is_locked != was_locked.replace(is_locked) {
                    send(if is_locked {
                        Event::CursorLocked
                    } else {
                        Event::CursorFreed
                    });
                }
            })
        };

        let on_error = Closure::<dyn Fn()>::new(move || send(Event::CursorLockRefused));

        for (name, listener) in [(Self::CHANGE, &on_change), (Self::ERROR, &on_error)] {
            let _ = document
                .add_event_listener_with_callback(name, listener.as_ref().unchecked_ref())
                .ok()?;
        }

        Some(Self {
            document,
            on_change,
            on_error,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for Listeners {
    fn drop(&mut self) {
        for (name, listener) in [
            (Self::CHANGE, &self.on_change),
            (Self::ERROR, &self.on_error),
        ] {
            let _ = self
                .document
                .remove_event_listener_with_callback(name, listener.as_ref().unchecked_ref());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_starts_when_its_answer_is_heard_and_ends_when_freed() {
        let mut lock = CursorLock::default();

        assert_eq!(lock.request(LockRequest::Lock), Some(Action::Lock));
        assert!(!lock.is_locked());

        assert_eq!(lock.hear(&Event::CursorLocked), None);
        assert!(lock.is_locked());

        assert_eq!(lock.request(LockRequest::Free), Some(Action::Free));
        assert!(!lock.is_locked());

        assert_eq!(lock.hear(&Event::CursorFreed), None);
        assert_eq!(lock, CursorLock::Free);
    }

    #[test]
    fn a_refused_lock_can_be_requested_again() {
        let mut lock = CursorLock::default();

        let _ = lock.request(LockRequest::Lock);
        let _ = lock.hear(&Event::CursorLockRefused);

        assert_eq!(lock, CursorLock::Free);
        assert_eq!(lock.request(LockRequest::Lock), Some(Action::Lock));
    }

    #[test]
    fn a_lock_can_end_from_outside() {
        let mut lock = CursorLock::Locked;

        assert_eq!(lock.hear(&Event::CursorFreed), None);
        assert_eq!(lock, CursorLock::Free);
        assert_eq!(lock.request(LockRequest::Free), None);
    }

    #[test]
    fn a_lock_granted_after_it_was_freed_is_freed_again() {
        let mut lock = CursorLock::default();

        let _ = lock.request(LockRequest::Lock);
        assert_eq!(lock.request(LockRequest::Free), Some(Action::Free));

        assert_eq!(lock.hear(&Event::CursorLocked), Some(Action::Free));
        assert!(!lock.is_locked());

        let _ = lock.hear(&Event::CursorFreed);
        assert_eq!(lock, CursorLock::Free);
    }

    #[test]
    fn a_lock_requested_while_freeing_outlives_the_answer_to_the_latter() {
        let mut lock = CursorLock::Locked;

        let _ = lock.request(LockRequest::Free);
        assert_eq!(lock.request(LockRequest::Lock), Some(Action::Lock));

        let _ = lock.hear(&Event::CursorFreed);
        let _ = lock.hear(&Event::CursorLocked);
        assert!(lock.is_locked());
    }

    #[test]
    fn every_request_of_a_locked_cursor_is_answered() {
        let mut lock = CursorLock::Locked;

        assert_eq!(lock.request(LockRequest::Lock), Some(Action::Confirm));
        assert!(lock.is_locked());
    }
}
