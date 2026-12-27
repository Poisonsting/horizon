//! The `block_entity_animation_tick` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The mod block entity `entity` at `pos` in `level` has ticked for animation.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "block_entity",
        key = "entity",
        neoforge = "none"
    )]
    fn block_entity_animation_tick(
        entity: BlockEntityRef,
        pos: [i32; 3],
        level: LevelRef,
        tick: u32,
    );
}
