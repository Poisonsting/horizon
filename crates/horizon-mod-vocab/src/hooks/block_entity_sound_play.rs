//! The `block_entity_sound_play` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The mod block entity `entity` at `pos` in `level` needs to play a custom sound.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "block_entity",
        key = "entity",
        neoforge = "none"
    )]
    fn block_entity_sound_play(
        entity: BlockEntityRef,
        pos: [i32; 3],
        level: LevelRef,
        sound_id: &str,
    );
}
