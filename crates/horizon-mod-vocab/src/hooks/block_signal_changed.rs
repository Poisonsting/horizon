//! The `block_signal_changed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The redstone signal at `pos` in `level` has changed.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block",
        key = "block_state",
        neoforge = "none"
    )]
    fn block_signal_changed(
        block_state: BlockState,
        level: LevelRef,
        pos: [i32; 3],
        old_signal: u8,
        new_signal: u8,
    );
}
