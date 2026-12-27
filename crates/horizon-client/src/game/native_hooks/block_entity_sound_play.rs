use super::*;

impl Game<'_> {
    /// Fire block_entity_sound_play for the block entity at pos.
    pub(in crate::game) fn native_block_entity_sound_play(
        &mut self,
        call: mod_api::BlockEntitySoundPlayCall,
    ) {
        self.fire_block_entity_sound_play(call);
    }
}
