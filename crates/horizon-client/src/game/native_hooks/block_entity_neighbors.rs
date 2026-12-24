use super::*;
impl GameLevel<'_> {
    pub(in crate::game) fn native_on_neighbor_change(
        &self,
        dimension: LevelDimension,
        pos: BlockPos,
        state: BlockStateId,
        neighbor: BlockPos,
    ) {
        self.fire_on_neighbor_change(dimension, pos, state, neighbor);
    }
    pub(in crate::game) fn native_weak_changes(
        &self,
        dimension: LevelDimension,
        pos: BlockPos,
        state: BlockStateId,
        receive: &mut bool,
    ) {
        self.fire_weak_changes(dimension, pos, state, receive);
    }
}

impl horizon_world::level::BlockEntityNeighbors for GameLevel<'_> {
    fn observe_block_entity_neighbor(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        neighbor: BlockPos,
    ) {
        if self.native_authoritative {
            self.native_on_neighbor_change(self.dimension, pos, state, neighbor);
            
            // Fire block_entity_neighbor_changed hook for mod block entities
            // that might care about neighbor changes
            if let Some(mod_entity) = self.world.block_entity(pos).mod_entity() {
                let old_state = self.world.block(neighbor.0, neighbor.1, neighbor.2);
                let new_state = self.world.block(neighbor.0, neighbor.1, neighbor.2);
                self.fire_block_entity_neighbor_changed(
                    [pos.0, pos.1, pos.2],
                    mod_api::LevelRef::new(self.world.level_ref),
                    mod_api::BlockStateRecord::new(old_state.0),
                    mod_api::BlockStateRecord::new(new_state.0),
                );
            }
        }
    }
    fn receives_weak_changes(&self, pos: BlockPos, state: BlockStateId) -> bool {
        let mut receive = false;
        if self.native_authoritative {
            self.native_weak_changes(self.dimension, pos, state, &mut receive);
        }
        receive
    }
}
