use super::*;

impl Game<'_> {
    /// Fire block_entity_type_add_blocks for registration context.
    pub(in crate::game) fn native_block_entity_type_add_blocks(
        context: &mod_api::RegistrationContext,
        additions: &mut Vec<(mod_api::BlockEntityTypeKey, mod_api::BlockKey)>,
    ) {
        Self::fire_block_entity_type_add_blocks(context, additions);
    }
}
