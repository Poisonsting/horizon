use super::*;

impl Game<'_> {
    /// Fire block_signal_changed for the block at pos whose signal changed.
    pub(in crate::game) fn native_block_signal_changed(
        &mut self,
        call: mod_api::BlockSignalChangedCall,
    ) {
        self.fire_block_signal_changed(super::fire::BlockSignalChangedCall {
            block_state: horizon_world::registry::BlockStateId(call.block_state.block().0),
            level: call.level,
            pos: call.pos,
            old_signal: call.old_signal,
            new_signal: call.new_signal,
        });
    }
}
