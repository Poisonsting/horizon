//! The `block_entity_state_changed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The mod block entity `entity` at `pos` in `level` has changed state.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block_entity",
        key = "entity",
        neoforge = "none"
    )]
    fn block_entity_state_changed(
        entity: BlockEntityRef,
        pos: [i32; 3],
        level: LevelRef,
        from_state: u32,
        to_state: u32,
    );
}
