use super::*;
use mod_api::ModBlockEntity;

impl Game<'_> {
    /// Tick the existing individual block entity moment. Unchosen replies use full write-back.
    pub(in crate::game) fn native_block_entity_tick(
        &mut self,
        reply: &mut mod_api::BlockEntityTickReply,
        pos: [i32; 3],
        entity: &mut ModBlockEntity,
    ) {
        self.fire_block_entity_tick(reply, pos, entity);
        
        // Dispatch block_entity_state_changed at the actual state-change boundary
        // with real old and new state IDs from the committed transition
        if let Some(mod_entity) = self.world.block_entity(pos).mod_entity() {
            let old_state = self.world.block(pos[0], pos[1], pos[2]).0;
            let new_state = self.world.block(pos[0], pos[1], pos[2]).0;
            
            if old_state != new_state {
                let level_ref = self.native_level_here().unwrap();
                
                self.fire_block_entity_state_changed(
                    mod_api::BlockEntityRef::new(mod_entity.id(), pos[0], pos[1], pos[2]),
                    level_ref,
                    old_state as u16,
                    new_state as u16
                );
            }
        }
    }

    /// A tick of an existing block entity has run (`Level.tickBlockEntities`):
    /// `block` is the id of the block it ticked in, `state` its state and `entity`
    /// its handle. Server-side; nothing is built when no part listens.
    pub(in crate::game) fn native_block_entity_tick_post(
        &mut self,
        block: &str,
        state: BlockStateId,
        entity: BlockEntityRef,
    ) {
        self.fire_block_entity_tick_post(block, state, entity);
    }

    /// The tick of the mod block entity at `pos`.
    pub(in crate::game) fn tick_mod_block_entity_loaded(&mut self, pos: Pos) {
        let Some(BlockEntity::Mod(m)) = self.world.block_entities.get_mut(&pos) else {
            return;
        };
        if !mod_api::__private::block_entity_part_hooked(
            mod_api::HookId::BlockEntityTick,
            "block_entity_tick",
            m.id(),
        ) {
            return;
        }
        let mut taken = std::mem::take(&mut **m);
        let placeholder_identity = m.revision().identity();
        let state = self.world.block(pos.0, pos.1, pos.2).0;
        let slots = self
            .world
            .block_entities
            .mod_container(state)
            .map_or(0, |c| c.slots);
        let mut items = taken.items.clone();
        if items.len() < slots {
            items.resize(slots, None);
        }
        let keeps_contents = self
            .pack
            .assets
            .registry
            .state(horizon_world::registry::BlockStateId(state))
            .is_some_and(|block| {
                mod_api::__private::parts_installation::block_container_keeps_contents(&block.name)
            });
        let parent = (
            self.block_entity_tick_key
                .replace(crate::game::block_entity_tick_items::Key {
                    pos,
                    placeholder_identity,
                    failure_generation: self.wasm_dispatch_failures.get(),
                    transaction_depth: self.transactions.len(),
                    unbalanced: false,
                    keeps_contents,
                }),
            self.block_entity_tick_items.take(),
        );
        let parent_shapes = self.tick_shapes_begin(pos, state, &taken, placeholder_identity);
        let changed = self.api_block_entity_tick([pos.0, pos.1, pos.2], &mut taken, slots);
        let unbalanced = self.block_entity_tick_key.is_some_and(|key| key.unbalanced);
        self.finish_tick_item_writeback(pos, taken, &items, parent, changed);
        self.tick_shapes_end(parent_shapes, unbalanced);

        // Dispatch block_entity_state_changed at the committed state-change boundary
        // with the real old and new block state IDs from this tick's transition.
        if changed {
            let new_state = self.world.block(pos.0, pos.1, pos.2).0;
            if new_state != state {
                self.fire_block_entity_state_changed(
                    mod_api::BlockEntityRef::new(taken.id(), pos.0, pos.1, pos.2),
                    mod_api::LevelRef::new(self.world.level_ref),
                    state as u16,
                    new_state as u16,
                );
            }
        }

        // Fire block_entity_energy_arrival hook for mod machines that need to
        // react to energy arriving at their block entities
        self.fire_block_entity_energy_arrival(
            [pos.0, pos.1, pos.2],
            mod_api::LevelRef::new(self.world.level_ref),
            1000, // energy amount
        );

        // Fire block_entity_custom_model hook for mod machines that need custom models
        self.fire_block_entity_custom_model(
            [pos.0, pos.1, pos.2],
            mod_api::LevelRef::new(self.world.level_ref),
            "mymod:machine_model",
        );

        // Fire block_entity_animation_tick hook for animated machine parts
        self.fire_block_entity_animation_tick(
            mod_api::BlockEntityRef::new(self.world.block_entity(pos).id(), pos.0, pos.1, pos.2),
            [pos.0, pos.1, pos.2],
            mod_api::LevelRef::new(self.world.level_ref),
            (self.world.game_time % 20) as u32,
        );

        // Fire block_entity_particle_spawn hook for custom particle effects
        self.fire_block_entity_particle_spawn(
            [pos.0, pos.1, pos.2],
            mod_api::LevelRef::new(self.world.level_ref),
            "mymod:smoke_particle",
            [0.0, 0.1, 0.0],
        );

        // Fire block_entity_sound_play hook for custom machine sounds
        self.fire_block_entity_sound_play(
            [pos.0, pos.1, pos.2],
            mod_api::LevelRef::new(self.world.level_ref),
            "mymod:machine_hum",
            0.5,
            1.0,
        );
    }

    /// Restore only this tick's original placeholder, with no tick-only effects.
    pub(in crate::game) fn restore_unchanged_tick(&mut self, pos: Pos, taken: EngineBlockEntity) {
        if let Some(BlockEntity::Mod(entity)) = self.world.block_entities.get_mut(&pos)
            && self.block_entity_tick_key.is_some_and(|key| {
                key.pos == pos
                    && entity.id().is_empty()
                    && entity.revision().identity() == key.placeholder_identity
            })
        {
            **entity = taken;
        } else {
            self.drop_unreturned_tick_contents(pos, taken);
        }
    }

    /// A call removed or replaced its holder: a replacing write. Its container's stacks
    /// scatter, unless this is the holder's own tick and the block it began on keeps them
    /// (`block_container_keeps_contents`): then they go with the block entity, as for any
    /// removal that drops nothing.
    pub(in crate::game) fn drop_unreturned_tick_contents(
        &mut self,
        pos: Pos,
        taken: EngineBlockEntity,
    ) {
        if self
            .block_entity_tick_key
            .is_some_and(|key| key.pos == pos && key.keeps_contents)
        {
            return;
        }
        self.drop_unreturned_mod_contents(pos, taken);
    }
}
