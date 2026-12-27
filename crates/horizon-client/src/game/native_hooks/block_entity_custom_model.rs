use super::*;

impl Game<'_> {
    /// Fire block_entity_custom_model for the block entity at pos.
    pub(in crate::game) fn native_block_entity_custom_model(
        &mut self,
        call: mod_api::BlockEntityCustomModelCall,
    ) {
        self.fire_block_entity_custom_model(call);
    }
}
