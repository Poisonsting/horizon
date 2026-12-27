//! The `block_entity_neighbor_changed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The block at `pos` in `level` has changed state.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block_entity",
        key = "block_entity_ref",
        neoforge = "none"
    )]
    fn block_entity_neighbor_changed(
        block_entity_ref: BlockEntityRef,
        level: LevelRef,
        pos: [i32; 3],
        old_state: BlockStateRecord,
        new_state: BlockStateRecord,
    );
}
