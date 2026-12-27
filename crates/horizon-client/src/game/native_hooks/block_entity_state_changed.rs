use super::*;

impl Game<'_> {
    /// Fire block_entity_state_changed for the block entity at pos.
    pub(in crate::game) fn native_block_entity_state_changed(
        &mut self,
        call: mod_api::BlockEntityStateChangedCall,
    ) {
        self.fire_block_entity_state_changed(call);
    }
}
