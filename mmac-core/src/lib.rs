//! m&mac safety engine.
//!
//! Rust owns every scan result and every filesystem action. The WebView only
//! ever receives opaque candidate IDs and sanitized display data; it can never
//! pass a raw path to a delete or trash function.
//!
//! Non-negotiable rules implemented here:
//! 1. Fail closed — if anything is uncertain, skip it.
//! 2. Revalidate `(st_dev, st_ino)` and `symlink_metadata` right before moving.
//! 3. Protect descendants inside parent folders (no moving ancestors of
//!    protected locations, no descending into atomic bundles).
//! 4. Local recovery journal (original path -> Trash path).
//! 5. Permanent deletion disabled — items go through the native macOS Trash API.

pub mod disk;
pub mod duplicates;
pub mod meta;
pub mod models;
pub mod paths;
pub mod quoting;
pub mod scanner;
pub mod session;
pub mod text;
pub mod time;
pub mod trash;

pub use models::*;
pub use session::*;
pub use text::{AppError, I18n};
