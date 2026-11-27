//! Logic of the plugin (WASM, wasmi sandbox).
//!
//! The rules of `plugin.model.toml` (trimmed texts, defaults, ranges, the guard on delete) are in `generated.rs`:
//! `mosaikit-plugin gen` rewrites it, so change the model and not that file. Your own rules go in `custom.rs`; your own
//! commands (called from the UI with `msk.call`) go in the list below.

mod custom;
mod generated;

generated::plugin_with! {
    // commands: { "task.archive" => custom::archive },
    commands: {},
}
