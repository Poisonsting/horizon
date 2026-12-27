//! The `block_entity_progress_tick` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The mod block entity `entity` at `pos` in `level` has made progress.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block_entity",
        key = "entity",
        neoforge = "none"
    )]
    fn block_entity_progress_tick(
        entity: BlockEntityRef,
        pos: [i32; 3],
        level: LevelRef,
        progress: u32,
        max_progress: u32,
    );
}
