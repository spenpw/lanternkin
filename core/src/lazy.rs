//! Values worked out on first use. The calculator has no std, and only ever one thread.
#[cfg(not(target_arch = "ez80"))]
pub use std::sync::LazyLock as Lazy;

#[cfg(target_arch = "ez80")]
pub struct Lazy<T> { value: core::cell::OnceCell<T>, make: fn() -> T }
#[cfg(target_arch = "ez80")]
impl<T> Lazy<T> { pub const fn new(make: fn() -> T) -> Self { Lazy { value: core::cell::OnceCell::new(), make } } }
#[cfg(target_arch = "ez80")]
impl<T> core::ops::Deref for Lazy<T> { type Target = T; fn deref(&self) -> &T { self.value.get_or_init(self.make) } }
// SAFETY: nothing on the calculator starts a second thread, and no interrupt handler of ours reads these.
#[cfg(target_arch = "ez80")]
unsafe impl<T> Sync for Lazy<T> {}
