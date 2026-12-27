//! The `block_entity_tick_post` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The server tick of an existing block entity has run.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block_entity",
        key = "block",
        neoforge = "none"
    )]
    fn block_entity_tick_post(
        block: &str,
        state: BlockStateId,
        entity: BlockEntityRef,
    );
}
