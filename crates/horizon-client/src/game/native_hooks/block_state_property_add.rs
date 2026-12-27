use super::*;

impl Game<'_> {
    /// Fire block_state_property_add for the block state.
    pub(in crate::game) fn native_block_state_property_add(
        &mut self,
        call: mod_api::BlockStatePropertyAddCall,
    ) {
        self.fire_block_state_property_add(super::fire::BlockStatePropertyAddCall {
            state: horizon_world::registry::BlockStateId(call.state.block().0),
            property_name: call.property_name,
            default_value: call.default_value,
        });
    }
}
