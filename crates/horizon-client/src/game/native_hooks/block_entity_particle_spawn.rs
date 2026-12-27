use super::*;

impl Game<'_> {
    /// Fire block_entity_particle_spawn for the block entity at pos.
    pub(in crate::game) fn native_block_entity_particle_spawn(
        &mut self,
        call: mod_api::BlockEntityParticleSpawnCall,
    ) {
        self.fire_block_entity_particle_spawn(call);
    }
}
