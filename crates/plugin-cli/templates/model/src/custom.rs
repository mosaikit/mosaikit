//! Your rules. `mosaikit-plugin gen` writes this file once and never touches it again.

use mosaikit_plugin_sdk::prelude::*;

/// Runs after the generated rules, when an item is created or updated (`hook.resource` is the entity, `hook.hook` is
/// `before_create` or `before_update`). Return the values, changed or not, or refuse with `Err`.
pub fn before_save(_ctx: &Ctx, _hook: &Hook, values: Values) -> Result<Values> {
    Ok(values)
}

/// Runs after the generated guards, when an item goes to the trash. `Err` stops it: the item stays where it was.
pub fn after_delete(_ctx: &Ctx, _hook: &Hook) -> Result<()> {
    Ok(())
}
