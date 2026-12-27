//! The `block_entity_custom_model` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The mod block entity `entity` at `pos` in `level` needs a custom model.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "block_entity",
        key = "entity",
        neoforge = "none"
    )]
    fn block_entity_custom_model(
        entity: BlockEntityRef,
        pos: [i32; 3],
        level: LevelRef,
        model_id: &str,
    );
}
