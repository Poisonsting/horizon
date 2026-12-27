use super::*;

impl Game<'_> {
    /// Fire block_entity_animation_tick for the block entity at pos.
    pub(in crate::game) fn native_block_entity_animation_tick(
        &mut self,
        call: mod_api::BlockEntityAnimationTickCall,
    ) {
        self.fire_block_entity_animation_tick(call);
    }
}
