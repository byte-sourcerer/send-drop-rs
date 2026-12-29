#![no_std]
#![feature(marker_trait_attr)]
#![deny(missing_docs)]
#![doc = include_str!("../README.md")]

#[cfg(feature = "alloc")]
extern crate alloc;

use core::mem::{ManuallyDrop, MaybeUninit};

/// A value whose destruction can be delegated to another thread.
///
/// All `Send` values qualify. The converse does not hold. For example, an
/// exclusive borrow of a lock guard can expire anywhere, even though using
/// that borrow on another thread could let the thread replace the guard.
///
/// # Safety
///
/// For every valid value, after the owner gives up access, it must be safe
/// to transport the value opaquely and run its full drop glue exactly once
/// on any thread. This includes field destructors, deallocation, and cleanup
/// during unwinding. The guarantee must hold after any safe use, including
/// shared access on other threads when `Self: Sync`.
///
/// Lifetimes, pinning and normal ownership rules still apply. This trait
/// alone does not authorize extracting the value on the destination thread,
/// calling arbitrary methods on it, or constructing references to it.
///
/// A type with no explicit `Drop` impl can still have thread-affine fields.
/// For example, dropping an `Option<MutexGuard<'_, u32>>` can unlock a mutex.
///
/// ```compile_fail
/// use send_drop::SendDrop;
/// use std::sync::MutexGuard;
/// fn check<T: SendDrop>() {}
/// check::<Option<MutexGuard<'static, u32>>>();
/// ```
///
/// ```compile_fail
/// use send_drop::SendDrop;
/// fn check<T: SendDrop>() {}
/// check::<std::rc::Rc<u32>>();
/// ```
#[marker]
pub unsafe trait SendDrop {}

// SAFETY: Send permits transferring ownership, including destruction.
unsafe impl<T: Send + ?Sized> SendDrop for T {}

// SAFETY: Neither wrapper runs the destructor of its contents.
unsafe impl<T: ?Sized> SendDrop for ManuallyDrop<T> {}
unsafe impl<T> SendDrop for MaybeUninit<T> {}

// SAFETY: Dropping a borrow does not touch or destroy its referent.
unsafe impl<T: ?Sized> SendDrop for &T {}
unsafe impl<T: ?Sized> SendDrop for &mut T {}

// SAFETY: Drop glue only destroys the initialized components.
unsafe impl<T: SendDrop> SendDrop for Option<T> {}
unsafe impl<T: SendDrop, E: SendDrop> SendDrop for Result<T, E> {}
unsafe impl<T: SendDrop, U: SendDrop> SendDrop for (T, U) {}
unsafe impl<T: SendDrop, const N: usize> SendDrop for [T; N] {}
unsafe impl<T: SendDrop> SendDrop for [T] {}

// SAFETY: These impls use the global allocator, which permits deallocation
// on any thread. Only the initialized elements need to be destroyed.
#[cfg(feature = "alloc")]
unsafe impl<T: SendDrop + ?Sized> SendDrop for alloc::boxed::Box<T> {}
#[cfg(feature = "alloc")]
unsafe impl<T: SendDrop> SendDrop for alloc::vec::Vec<T> {}
