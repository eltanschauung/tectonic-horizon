fn snow(value: i32) -> i32 {
    let config = ::tectonic_horizon::runtime::config();
    value.saturating_add(if ::tectonic_horizon::runtime::active() && config.general.mod_enabled {
        config.general.snow_start_offset
    } else {
        0
    })
}
