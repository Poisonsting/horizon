use super::*;

impl Game<'_> {
    /// Fire block_state_property_update for the block state.
    pub(in crate::game) fn native_block_state_property_update(
        &mut self,
        call: mod_api::BlockStatePropertyUpdateCall,
    ) {
        self.fire_block_state_property_update(super::fire::BlockStatePropertyUpdateCall {
            state: horizon_world::registry::BlockStateId(call.state.block().0),
            property_name: call.property_name,
            old_value: call.old_value,
            new_value: call.new_value,
        });
    }
}
