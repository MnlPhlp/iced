/// A request to lock the mouse cursor in place, or to free it.
///
/// A widget makes one with [`Shell::lock_cursor`] and [`Shell::free_cursor`].
///
/// [`Shell::lock_cursor`]: crate::Shell::lock_cursor
/// [`Shell::free_cursor`]: crate::Shell::free_cursor
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LockRequest {
    /// Lock the cursor: it stays where it is, hidden.
    Lock,

    /// Free the cursor.
    Free,
}
