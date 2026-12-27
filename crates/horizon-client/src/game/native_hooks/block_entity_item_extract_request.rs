use super::*;

impl Game<'_> {
    /// Fire block_entity_item_extract_request for the machine at pos supplying item extraction.
    pub(in crate::game) fn native_block_entity_item_extract_request(
        &mut self,
        call: mod_api::BlockEntityItemExtractRequestCall,
    ) {
        self.fire_block_entity_item_extract_request(call);
    }
}
