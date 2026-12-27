//! What the app works with, free of any window: a checklist and its file.
//! The desktop app and the command line both build on this crate.
mod checklist;
mod file;

pub use checklist::{Checklist, Item, Priority, Progress};
pub use file::{FileError, load, save, save_private};
