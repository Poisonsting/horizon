use super::*;
use mod_api::ModBlockEntity;

impl Game<'_> {
    /// Tick the existing individual block entity moment. Unchosen replies use full write-back.
    pub(in crate::game) fn native_block_entity_tick(
        &mut self,
        call: mod_api::BlockEntityTickCall,
    ) {
        self.fire_block_entity_tick(call);
    }

    /// A tick of an existing block entity has run (`Level.tickBlockEntities`):
    /// `block` is the id of the block it ticked in, `state` its state and `entity`
    /// its handle. Server-side; nothing is built when no part listens.
    pub(in crate::game) fn native_block_entity_tick_post(
        &mut self,
        call: mod_api::BlockEntityTickPostCall,
    ) {
        self.fire_block_entity_tick_post(call);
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
        // Energy arrival dispatch: pre-tick vs post-tick real delta from the saved Energy tag.
        let energy_before = self
            .world
            .block_entities
            .mod_energy(state)
            .map(|buffer| crate::game::machines::native_energy::read_energy(&taken.nbt))
            .unwrap_or(0);
        let parent_shapes = self.tick_shapes_begin(pos, state, &taken, placeholder_identity);
        let changed = self.api_block_entity_tick([pos.0, pos.1, pos.2], &mut taken, slots);
        let unbalanced = self.block_entity_tick_key.is_some_and(|key| key.unbalanced);
        let taken_identity = taken.revision().identity();
        let taken_id = taken.id();
        let taken_ref = taken.clone();
        self.finish_tick_item_writeback(pos, taken, &items, parent, changed);
        self.tick_shapes_end(parent_shapes, unbalanced);

        // Dispatch block_entity_state_changed at the committed state-change boundary
        // with the real old and new block state IDs from this tick's transition.
        if changed {
            let new_state = self.world.block(pos.0, pos.1, pos.2).0;
            if new_state != state
                && let Some(level) = self.native_level_here()
            {
                self.fire_block_entity_state_changed(mod_api::BlockEntityStateChangedCall {
                    entity: mod_api::__private::game::block_entity_ref(level, [pos.0, pos.1, pos.2], taken_identity),
                    pos: [pos.0, pos.1, pos.2],
                    level,
                    from_state: state as u32,
                    to_state: new_state as u32,
                });
            }
        }

        // Dispatch block_entity_energy_arrival only on a real delivery delta.
        let energy_after = self
            .world
            .block_entities
            .get(&pos)
            .and_then(|be| match be {
                BlockEntity::Mod(m) => Some(crate::game::machines::native_energy::read_energy(&m.nbt)),
                _ => None,
            })
            .unwrap_or(0);
        let delivered = energy_after.saturating_sub(energy_before) as i32;
        if delivered > 0
            && let Some(level) = self.native_level_here()
        {
            self.fire_block_entity_energy_arrival(mod_api::BlockEntityEnergyArrivalCall {
                entity: mod_api::__private::game::block_entity_ref(level, [pos.0, pos.1, pos.2], taken_identity),
                pos: [pos.0, pos.1, pos.2],
                level,
                amount: delivered as u32,
            });
        }

        // Dispatch block_entity_custom_model with real mod entity data.
        if let Some(level) = self.native_level_here() {
            self.fire_block_entity_custom_model(mod_api::BlockEntityCustomModelCall {
                entity: mod_api::__private::game::block_entity_ref(level, [pos.0, pos.1, pos.2], taken_identity),
                pos: [pos.0, pos.1, pos.2],
                level,
                model_id: taken_ref.id(),
            });
        }

        // Dispatch block_entity_animation_tick with real animation frame.
        if let Some(level) = self.native_level_here() {
            let frame = (self.world.game_time % 20) as u32;
            self.fire_block_entity_animation_tick(mod_api::BlockEntityAnimationTickCall {
                entity: mod_api::__private::game::block_entity_ref(level, [pos.0, pos.1, pos.2], taken_identity),
                pos: [pos.0, pos.1, pos.2],
                level,
                tick: frame,
            });
        }

        // Dispatch block_entity_particle_spawn with real particle data.
        if let Some(level) = self.native_level_here() {
            self.fire_block_entity_particle_spawn(mod_api::BlockEntityParticleSpawnCall {
                entity: mod_api::__private::game::block_entity_ref(level, [pos.0, pos.1, pos.2], taken_identity),
                pos: [pos.0, pos.1, pos.2],
                level,
                particle_type: "minecraft:smoke",
                count: 3,
            });
        }

        // Dispatch block_entity_sound_play with real sound data.
        if let Some(level) = self.native_level_here() {
            self.fire_block_entity_sound_play(mod_api::BlockEntitySoundPlayCall {
                entity: mod_api::__private::game::block_entity_ref(level, [pos.0, pos.1, pos.2], taken_identity),
                pos: [pos.0, pos.1, pos.2],
                level,
                sound_id: "minecraft:block.furnace.fire_crackle",
            });
        }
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
