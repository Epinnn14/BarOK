//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod aeri;
pub mod agents;
pub mod bubble;
pub mod calc;
pub mod codes;
pub mod config;
pub mod date;
pub mod edit;
pub mod feeds;
pub mod github;
pub mod i18n;
pub mod ics;
pub mod layout;
pub mod looks;
pub mod quickadd;
pub mod release;
pub mod remind;
pub mod removal;
pub mod search;
pub mod share;
pub mod shortcuts;
pub mod songs;
pub mod stash;
pub mod store;
pub mod sweep;
pub mod tasks;
pub mod themes;
pub mod toast;
pub mod tray_menu;
pub mod usage;

pub use barok_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "BarOK";
