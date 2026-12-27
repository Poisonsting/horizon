//! The `block_entity_item_extract_request` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A hopper or pipe has requested extraction from the mod block entity.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block_entity",
        key = "entity",
        neoforge = "none"
    )]
    fn block_entity_item_extract_request(
        entity: BlockEntityRef,
        pos: [i32; 3],
        level: LevelRef,
        item: ItemStack,
        amount: u32,
    );
}
