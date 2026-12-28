//! # Flexible Array
//!
//! The `flex_array` crate provides a `#[no_std]` flexible array similar to `std::Vec`, but with
//! greater control over memory usage. It allows customization of the types used for length,
//! capacity, and indexing operations, making it more efficient in certain use cases.
//!
//! ## Why Use `FlexArr`?
//!
//! I wrote `FlexArr` to address some limitations of Rust’s standard `std::Vec`:
//!
//! - **Reduced Memory Overhead**: The `std::Vec` on a 64-bit system typically uses 24 bytes.
//!   By specifying a smaller type for length and capacity (e.g., `u32`), `FlexArr` can reduce
//!   this to just 16 bytes, helping one optimizing memory usage.
//!
//! - **Fallible Allocations**: Instead of panicking on allocation failure, `FlexArr` returns an
//!   error, allowing for more robust or graceful error handling. While `std::Vec` has some fallible
//!   methods, most are still unstable.
//!
//! - **Custom Allocator Support**: Rust’s standard allocator API was just recently stabilized yay!.
//!   `FlexArr` now uses that to allow custom allocators. The `AltAllocator` trait has been made just
//!   an alias of the `Allocator` for compatibility. Now with `FlexArr`, you can easily use custom
//!   memory allocators using the core library `Allocator` trait.
//!
//! ## Feature Flags
//!
//! - `std_alloc` – Enables `std::alloc::Global` as the default allocator which implements `Allocator`. Useful for a std environment.

#![no_std]

#[cfg(any(feature = "std_alloc", test))]
extern crate std;

mod flex_array;
pub mod types;

pub use flex_array::FlexArr;

/// Aliases for compatibility.
pub mod alloc {
    /// Just an alias of `core::alloc::AllocError``
    ///
    /// Exists to maintain compatibility.
    pub use core::alloc::AllocError;
    /// Just an alias of `core::alloc::Allocator`
    ///
    /// Exists to maintain compatibility.
    pub use core::alloc::Allocator as AltAllocator;
    #[cfg(feature = "std_alloc")]
    pub use std::alloc::Global;
}
