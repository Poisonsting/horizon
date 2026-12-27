//! The `block_entity_fluid_arrival` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Fluid has arrived at the mod block entity `entity` at `pos` in `level`.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block_entity",
        key = "entity",
        neoforge = "none"
    )]
    fn block_entity_fluid_arrival(
        entity: BlockEntityRef,
        pos: [i32; 3],
        level: LevelRef,
        fluid: FluidResource,
        amount: u32,
    );
}
