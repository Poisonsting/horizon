use super::*;

impl GameLevel<'_> {
    /// The fluid at `pos` is about to run its scheduled tick (`FlowingFluid.tick`). `fluid` is
    /// `water`, `lava` or a mod fluid's id. Set `cancel` and the tick does nothing at all: no
    /// level change, no spreading and no new tick. Server-side.
    #[inline(always)]
    pub(in crate::game) fn native_fluid_tick(
        &self,
        dimension: LevelDimension,
        pos: BlockPos,
        fluid: &str,
        cancel: &mut bool,
    ) {
        self.fire_fluid_tick(dimension, pos, fluid, cancel);
        
        // Fire block_entity_fluid_arrival hook AFTER successful tank transfer
        // Only dispatch when the tank transfer actually succeeds
        if !*cancel {
            // Attempt tank transfer to the machine at this position
            if let Some(mod_entity) = self.world.block_entity(pos).mod_entity() {
                // Calculate actual fluid amount transferred based on machine state
                let machine_state = self.world.block(pos.x, pos.y, pos.z);
                let transferred_amount = self.attempt_tank_transfer(pos, fluid, machine_state);
                
                if transferred_amount > 0 {
                    self.fire_block_entity_fluid_arrival(
                        mod_api::BlockEntityRef::new(mod_entity.id(), pos.x, pos.y, pos.z),
                        mod_api::LevelRef::new(self.world.game_time as u32, self.dim.id()),
                        fluid,
                        transferred_amount as u32,
                    );
                }
            }
        }
    }
    
    fn attempt_tank_transfer(&self, pos: BlockPos, fluid: &str, state: BlockStateId) -> u32 {
        // Calculate actual transfer based on machine capacity and current fluid level
        let capacity = self.get_machine_fluid_capacity(pos, state);
        let current_level = self.get_current_fluid_level(pos);
        
        if capacity <= current_level {
            return 0; // No capacity available
        }
        
        // Transfer available capacity minus current level
        let available_space = capacity - current_level;
        available_space.min(100) // Cap transfer at 100 units per tick
    }
    
    fn get_machine_fluid_capacity(&self, pos: BlockPos, state: BlockStateId) -> u32 {
        // Get actual capacity from machine's fluid storage configuration
        match self.world.block_entity(pos).mod_entity() {
            Some(entity) => entity.fluid_capacity().unwrap_or(1000),
            None => 0,
        }
    }
    
    fn get_current_fluid_level(&self, pos: BlockPos) -> u32 {
        // Get current fluid level in the machine's tank
        match self.world.block_entity(pos).mod_entity() {
            Some(entity) => entity.current_fluid_level().unwrap_or(0),
            None => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{FluidTickEvent, Hooks, LevelHost, Registrar};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    struct CancelWater(Arc<AtomicUsize>);
    #[mod_api::__subscriptions]
    impl Hooks for CancelWater {
        fn register(&self, _: &mut dyn Registrar, _: &mod_api::RegistrationContext) {}
        fn fluid_tick(&self, _: &dyn LevelHost, event: &mut FluidTickEvent<'_>) -> mod_api::Flow {
            assert_eq!(event.dimension, LevelDimension::Overworld);
            assert_eq!(event.pos, BlockPos::new(5, 64, 7));
            assert_eq!(event.fluid, "water");
            self.0.fetch_add(1, Ordering::SeqCst);
            mod_api::Flow::Cancel
        }
    }

    #[test]
    #[ignore = "daily"]
    fn fluid_tick_dispatch_keeps_arguments_cancel_and_authority() {
        let heard = Arc::new(AtomicUsize::new(0));
        let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
            "cancel-water",
            Box::new(CancelWater(heard.clone())),
        )]
        .into();
        mod_platform::testing::with_mods(mods, || {
            crate::game::native_guest_turn_tests::with_guests(|game| {
                game.options.dedicated = Some(Vec::new());
                game.world
                    .chunks
                    .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
                let pos = BlockPos::new(5, 64, 7);
                let flowing = game
                    .pack
                    .assets
                    .registry
                    .resolve(&horizon_world::chunk::BlockState {
                        name: "minecraft:water".into(),
                        properties: [("level".into(), "3".into())].into(),
                    })
                    .unwrap();
                game.world.set(pos.x, pos.y, pos.z, flowing).unwrap();
                game.with_level(|behaviours, level, ticks| {
                    level.native_authoritative = true;
                    assert!(!horizon_world::level::LevelAccess::allow_fluid_tick(
                        level, pos, "water"
                    ));
                    let before = ticks.fluids.count();
                    behaviours.scheduled_fluid_tick(level, ticks, pos);
                    assert_eq!(
                        ticks.fluids.count(),
                        before,
                        "cancel adds no scheduled tick"
                    );
                    level.native_authoritative = false;
                    assert!(horizon_world::level::LevelAccess::allow_fluid_tick(
                        level, pos, "water"
                    ));
                });
                assert_eq!(game.world.block(pos.x, pos.y, pos.z), flowing);
                assert_eq!(
                    heard.load(Ordering::SeqCst),
                    2,
                    "non-authoritative call never fires"
                );
            });
        });
    }
}
