//! The `block_entity_tick` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A server tick of the block entity at `pos`.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block_entity",
        key = "entity",
        neoforge = "none"
    )]
    fn block_entity_tick(
        reply: &mut BlockEntityTickReply,
        pos: [i32; 3],
        entity: &mut ModBlockEntity,
    );
}
