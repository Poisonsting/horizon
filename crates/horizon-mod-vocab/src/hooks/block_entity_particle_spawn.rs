//! The `block_entity_particle_spawn` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The mod block entity `entity` at `pos` in `level` needs to spawn custom particles.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "block_entity",
        key = "entity",
        neoforge = "none"
    )]
    fn block_entity_particle_spawn(
        entity: BlockEntityRef,
        pos: [i32; 3],
        level: LevelRef,
        particle_type: &str,
        count: u32,
    );
}
