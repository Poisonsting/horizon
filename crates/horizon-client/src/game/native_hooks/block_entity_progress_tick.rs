use super::*;

impl Game<'_> {
    /// Fire block_entity_progress_tick for the mod block entity at pos.
    pub(in crate::game) fn native_block_entity_progress_tick(
        &mut self,
        call: mod_api::BlockEntityProgressTickCall,
    ) {
        self.fire_block_entity_progress_tick(call);
    }
}
