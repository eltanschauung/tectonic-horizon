// Moving the monument's root placement also moves its child frames.
fn monuments(value: i32, y: i32, width: i32, height: i32, depth: i32) -> i32 {
    let config = ::tectonic_horizon::runtime::config();
    if ::tectonic_horizon::runtime::active()
        && config.general.mod_enabled
        && (y, width, height, depth) == (39, 58, 23, 58)
    {
        return value.saturating_add(config.oceans.monument_offset);
    }
    value
}
