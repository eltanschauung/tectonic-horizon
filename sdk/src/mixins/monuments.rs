fn monuments(value: i32) -> i32 {
    let config = ::tectonic_horizon::runtime::config();
    if config.general.mod_enabled {
        value.saturating_add(config.oceans.monument_offset)
    } else {
        value
    }
}
