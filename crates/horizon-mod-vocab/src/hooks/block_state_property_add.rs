//! The `block_state_property_add` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A mod block needs a custom state property.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block",
        key = "state",
        neoforge = "none"
    )]
    fn block_state_property_add(
        state: BlockState,
        property_name: &str,
        default_value: &str,
    );
}
