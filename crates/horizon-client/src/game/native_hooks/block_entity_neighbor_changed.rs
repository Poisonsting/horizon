use super::*;

impl Game<'_> {
    /// Fire block_entity_neighbor_changed for the block entity at pos whose neighbor changed state.
    pub(in crate::game) fn native_block_entity_neighbor_changed(
        &mut self,
        call: mod_api::BlockEntityNeighborChangedCall,
    ) {
        self.fire_block_entity_neighbor_changed(call);
    }
}
