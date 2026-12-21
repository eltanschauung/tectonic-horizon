// Apply defaults before Horizon resolves packs and biome modifiers. The nested
// call goes through the other mods and the upstream generator cache unchanged.
fn tectonic(
    registry: &'static BlockRegistry,
    dir: &Path,
    overrides: &WorldgenOverrides,
) -> std::ops::ControlFlow<crate::Result<Arc<GeneratorData>>> {
    use std::collections::BTreeMap;
    use std::ops::ControlFlow;
    use std::cell::Cell;
    std::thread_local! { static APPLYING: Cell<bool> = const { Cell::new(false) }; }
    if APPLYING.replace(true) {
        return ControlFlow::Continue(());
    }
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) { APPLYING.set(false); }
    }
    let _reset = Reset;
    let config = ::tectonic_horizon::runtime::config();
    if !config.general.mod_enabled {
        return std::ops::ControlFlow::Continue(());
    }
    // Match Horizon's registry lifetime and pack key. Keep only the last
    // transformation. Never hold a lock while invoking another generator.
    type Entry = (std::path::PathBuf, &'static BlockRegistry, WorldgenOverrides, Arc<WorldgenOverrides>);
    static CACHE: std::sync::Mutex<Option<Entry>> = std::sync::Mutex::new(None);
    let hit = {
        let cache = CACHE.lock().unwrap_or_else(|err| err.into_inner());
        cache.as_ref().and_then(|(path, blocks, input, output)| {
            (path == dir && std::ptr::eq(*blocks, registry) && input == overrides)
                .then(|| Arc::clone(output))
        })
    };
    let result = hit.unwrap_or_else(|| {
        let bundles = ["noises", "densities", "settings", "rules", "biomes"];
        let mut result = overrides.clone();
        for bundle in bundles {
            let Ok(bytes) = std::fs::read(dir.join(::std::format!("{bundle}.json"))) else {
                continue;
            };
            let Ok(base) = serde_json::from_slice::<BTreeMap<String, String>>(&bytes) else {
                continue;
            };
            // Add defaults only. A world's own pack wins over terrain defaults.
            let mut generated = base.clone();
            ::tectonic_horizon::runtime::populate(bundle, &mut generated, config);
            for (key, json) in generated {
                if base.get(&key) != Some(&json) && !result.entries(bundle).any(|(id, _)| id == key) {
                    result.set(bundle, &key, json);
                }
            }
        }
        let output = Arc::new(result);
        *CACHE.lock().unwrap_or_else(|err| err.into_inner()) =
            Some((dir.to_owned(), registry, overrides.clone(), Arc::clone(&output)));
        output
    });
    if result.as_ref() == overrides {
        return ControlFlow::Continue(());
    }
    ControlFlow::Break(::horizon_client_lib::vanillagen::shared_data_with(dir, &result, registry))
}
