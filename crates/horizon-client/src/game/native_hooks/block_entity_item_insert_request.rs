use super::*;

impl Game<'_> {
    /// Fire block_entity_item_insert_request for the machine at pos receiving item insertion.
    pub(in crate::game) fn native_block_entity_item_insert_request(
        &mut self,
        call: mod_api::BlockEntityItemInsertRequestCall,
    ) {
        self.fire_block_entity_item_insert_request(call);
    }
}
