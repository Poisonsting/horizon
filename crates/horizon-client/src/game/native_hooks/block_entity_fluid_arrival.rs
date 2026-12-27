use super::*;

impl Game<'_> {
    /// Fire block_entity_fluid_arrival for the tank at pos receiving fluid.
    pub(in crate::game) fn native_block_entity_fluid_arrival(
        &mut self,
        call: mod_api::BlockEntityFluidArrivalCall,
    ) {
        self.fire_block_entity_fluid_arrival(call);
    }
}
