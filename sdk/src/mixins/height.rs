fn height(
    overrides: &WorldgenOverrides,
    level: &str,
) -> std::ops::ControlFlow<Option<LevelHeight>> {
    use ::tectonic_horizon::runtime as tectonic_horizon;

    let config = tectonic_horizon::config();
    if overrides.mod_enabled("tectonic_horizon") && config.general.mod_enabled
        && config.global_terrain.increased_height
        && level == "minecraft:overworld"
        && overrides.entries(horizon_world::worldgen::overrides::DIMENSIONS).all(|(id, _)| id != level)
        && overrides
            .entries(horizon_world::worldgen::overrides::DIMENSION_TYPES)
            .all(|(id, _)| id != level)
    {
        return std::ops::ControlFlow::Break(Some(LevelHeight {
            min_y: -64,
            height: 704,
            logical_height: 704,
            has_skylight: true,
            has_ceiling: false,
        }));
    }
    std::ops::ControlFlow::Continue(())
}
