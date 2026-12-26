use super::*;

impl Game<"_"> {
    /// Fire block_entity_custom_model for the block entity at pos.
    pub(in crate::game) fn native_block_entity_custom_model(
        &mut self,
        entity: mod_api::BlockEntityRef,
        pos: [i32; 3],
        level: mod_api::LevelRef,
        model_id: &str,
    ) {
        self.fire_block_entity_custom_model(entity, pos, level, model_id);
    }
}
