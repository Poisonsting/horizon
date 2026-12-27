use super::*;

impl Game<'_> {
    /// Fire block_entity_energy_arrival for the machine at pos receiving energy.
    pub(in crate::game) fn native_block_entity_energy_arrival(
        &mut self,
        call: mod_api::BlockEntityEnergyArrivalCall,
    ) {
        self.fire_block_entity_energy_arrival(call);
    }
}
