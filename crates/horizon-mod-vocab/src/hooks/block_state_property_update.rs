//! The `block_state_property_update` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A mod block's custom state property has changed.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block",
        key = "state",
        neoforge = "none"
    )]
    fn block_state_property_update(
        state: BlockState,
        property_name: &str,
        old_value: &str,
        new_value: &str,
    );
}
