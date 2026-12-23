//! Keep track of the lock of the mouse cursor in a window.
use crate::core::mouse::{Event, LockRequest};

/// The state of the cursor lock of a window.
///
/// Platforms answer a [`LockRequest`] with an [`Event`], sooner or later: a
/// browser grants a lock some time after the request. The state changes only
/// when [`settled`](Self::settle) with the answer, right before widgets receive
/// it; so they never receive relative motion before [`Event::CursorLocked`].
///
/// The platform is only asked for one thing at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorLock {
    #[default]
    Free,
    Locking,
    Locked,
    Freeing,
    /// A lock was requested while [`Freeing`](Self::Freeing).
    Relocking,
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

    /// Returns whether a request to lock the cursor waits for its answer.
    pub fn is_pending(self) -> bool {
        matches!(self, Self::Locking | Self::Freeing | Self::Relocking)
    }

    /// Takes in a [`LockRequest`] and returns what must be done, if anything.
    pub fn request(&mut self, request: LockRequest) -> Option<Action> {
        let (state, action) = match (request, *self) {
            (LockRequest::Lock, Self::Free) => (Self::Locking, Some(Action::Lock)),
            (LockRequest::Lock, Self::Locked) => (Self::Locked, Some(Action::Confirm)),
            (LockRequest::Lock, Self::Freeing) => (Self::Relocking, None),
            (LockRequest::Free, Self::Locking | Self::Locked) => {
                (Self::Freeing, Some(Action::Free))
            }
            (LockRequest::Free, Self::Relocking) => (Self::Freeing, None),
            (_, state) => (state, None),
        };

        *self = state;
        action
    }

    /// Takes in an answer of the platform and returns what must be done, if
    /// anything.
    pub fn settle(&mut self, answer: &Event) -> Option<Action> {
        let (state, action) = match (answer, *self) {
            (Event::CursorLocked, Self::Locking | Self::Relocking) => (Self::Locked, None),
            // Granted, but not wanted anymore
            (Event::CursorLocked, Self::Freeing) => (Self::Freeing, Some(Action::Free)),
            (Event::CursorFreed, Self::Relocking) => (Self::Locking, Some(Action::Lock)),
            (Event::CursorFreed, Self::Locked | Self::Freeing) => (Self::Free, None),
            (Event::CursorLockRefused, state) if state.is_pending() => (Self::Free, None),
            (_, state) => (state, None),
        };

        *self = state;
        action
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::Listeners;

#[cfg(target_arch = "wasm32")]
mod web {
    use crate::core::mouse::Event;

    use wasm_bindgen::{JsCast, JsValue, closure::Closure};

    use std::cell::Cell;

    /// The listeners that tell how a browser answers to pointer lock requests
    /// and when it ends a lock.
    pub struct Listeners {
        document: web_sys::Document,
        on_change: Closure<dyn Fn()>,
        on_error: Closure<dyn Fn()>,
    }

    impl Listeners {
        const CHANGE: &str = "pointerlockchange";
        const ERROR: &str = "pointerlockerror";

        /// Listens to the pointer lock of the given canvas.
        ///
        /// Returns [`None`] if the browser has no pointer lock.
        pub fn new(
            canvas: web_sys::HtmlCanvasElement,
            send: impl Fn(Event) + Clone + 'static,
        ) -> Option<Self> {
            if !JsValue::from("requestPointerLock").js_in(&canvas) {
                return None;
            }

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
                document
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_starts_with_its_answer_and_ends_when_freed() {
        let mut lock = CursorLock::default();

        assert_eq!(lock.request(LockRequest::Lock), Some(Action::Lock));
        assert!(!lock.is_locked());

        assert_eq!(lock.settle(&Event::CursorLocked), None);
        assert!(lock.is_locked());

        assert_eq!(lock.request(LockRequest::Free), Some(Action::Free));
        assert!(!lock.is_locked());

        assert_eq!(lock.settle(&Event::CursorFreed), None);
        assert_eq!(lock, CursorLock::Free);
    }

    #[test]
    fn a_refused_lock_can_be_requested_again() {
        let mut lock = CursorLock::default();

        let _ = lock.request(LockRequest::Lock);
        let _ = lock.settle(&Event::CursorLockRefused);

        assert_eq!(lock, CursorLock::Free);
        assert_eq!(lock.request(LockRequest::Lock), Some(Action::Lock));
    }

    #[test]
    fn a_lock_can_end_from_outside() {
        let mut lock = CursorLock::Locked;

        assert_eq!(lock.settle(&Event::CursorFreed), None);
        assert_eq!(lock, CursorLock::Free);
        assert_eq!(lock.request(LockRequest::Free), None);
    }

    #[test]
    fn a_lock_granted_after_it_was_freed_is_freed_again() {
        let mut lock = CursorLock::default();

        let _ = lock.request(LockRequest::Lock);
        assert_eq!(lock.request(LockRequest::Free), Some(Action::Free));

        assert_eq!(lock.settle(&Event::CursorLocked), Some(Action::Free));
        assert!(!lock.is_locked());

        let _ = lock.settle(&Event::CursorFreed);
        assert_eq!(lock, CursorLock::Free);
    }

    #[test]
    fn a_lock_requested_while_freeing_waits_until_the_cursor_is_free() {
        let mut lock = CursorLock::Locked;

        let _ = lock.request(LockRequest::Free);
        assert_eq!(lock.request(LockRequest::Lock), None);

        assert_eq!(lock.settle(&Event::CursorFreed), Some(Action::Lock));
        assert_eq!(lock.settle(&Event::CursorLocked), None);
        assert!(lock.is_locked());
    }

    #[test]
    fn a_pending_lock_that_is_freed_and_requested_again_is_granted_once() {
        let mut lock = CursorLock::default();

        assert_eq!(lock.request(LockRequest::Lock), Some(Action::Lock));
        assert_eq!(lock.request(LockRequest::Free), Some(Action::Free));
        assert_eq!(lock.request(LockRequest::Lock), None);

        assert_eq!(lock.settle(&Event::CursorLocked), None);
        assert!(lock.is_locked());
    }

    #[test]
    fn a_refusal_meant_for_another_window_changes_nothing() {
        for state in [CursorLock::Free, CursorLock::Locked] {
            let mut lock = state;

            assert!(!lock.is_pending());
            assert_eq!(lock.settle(&Event::CursorLockRefused), None);
            assert_eq!(lock, state);
        }
    }

    #[test]
    fn every_request_of_a_locked_cursor_is_answered() {
        let mut lock = CursorLock::Locked;

        assert_eq!(lock.request(LockRequest::Lock), Some(Action::Confirm));
        assert!(lock.is_locked());
    }
}
