//! Extend block entity validity after content registration.
pub trait Hooks {
    /// Extend existing types' valid blocks.
    #[hook(
        side = "both",
        context = "registration",
        contract = "collect",
        out = "additions",
        neoforge = "none"
    )]
    fn block_entity_type_add_blocks();
}
