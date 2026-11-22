mod terrain;
pub mod runtime;

use mod_api::*;
use ::serde_json::{self, Number, Value};
use std::io::Write;
use std::path::Path;

const ID: &str = "tectonic_horizon";
const SECTIONS: [&str; 6] = ["general", "global_terrain", "continents", "islands", "oceans", "biomes"];

fn label(key: &str) -> String {
    key.split('_').filter_map(|word| {
        let mut chars = word.chars();
        Some(chars.next()?.to_uppercase().collect::<String>() + chars.as_str())
    }).collect::<Vec<_>>().join(" ")
}

fn bounds(field: &str, integer: bool) -> (f64, f64, f64) {
    match field {
        "snow_start_offset" => (-512.0, 512.0, 1.0),
        "monument_offset" => (-128.0, 128.0, 1.0),
        "vertical_scale" | "continents_scale" | "erosion_scale" | "ridge_scale"
        | "noise_scale" | "temperature_scale" | "vegetation_scale" => (0.001, 100.0, 0.001),
        _ => (-100.0, 100.0, if integer { 1.0 } else { 0.001 }),
    }
}

fn save_config(path: &Path, key: &str, value: &str) -> Result<(), String> {
    let config = match std::fs::read_to_string(path) {
        Ok(text) => runtime::Config::from_json(&text)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => runtime::Config::default(),
        Err(e) => return Err(e.to_string()),
    };
    let mut doc = serde_json::to_value(config).map_err(|e| e.to_string())?;
    let field = SECTIONS.into_iter().find_map(|section| {
        doc.get(section)?.as_object()?.keys()
            .find(|field| format!("{section}_{field}") == key)
            .map(|field| (section, field.clone()))
    });
    let Some((section, field)) = field else { return Ok(()) };
    let target = &mut doc[section][&field];
    let bad_value = || format!("Invalid setting for {key}");
    *target = if target.is_boolean() {
        Value::Bool(value.parse().map_err(|_| bad_value())?)
    } else if target.is_i64() {
        let value: f64 = value.parse().map_err(|_| bad_value())?;
        if !value.is_finite() || value.fract() != 0.0 {
            return Err(bad_value());
        }
        Value::Number(Number::from(value as i64))
    } else {
        Value::Number(Number::from_f64(value.parse().map_err(|_| bad_value())?)
            .ok_or_else(bad_value)?)
    };
    let text = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
    runtime::Config::from_json(&text)?;
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let temp = path.with_extension(format!("json.menu-{}", std::process::id()));
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true)
        .open(&temp).map_err(|e| e.to_string())?;
    let written = writeln!(file, "{text}").and_then(|_| file.sync_all());
    drop(file);
    let result = written.and_then(|_| std::fs::rename(&temp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result.map_err(|e| e.to_string())
}

#[derive(Default)]
struct Tectonic;

#[mod_api::horizon_mod]
impl Hooks for Tectonic {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let config = runtime::load_config(&runtime::config_path());
        let Ok(doc) = serde_json::to_value(config) else { return };
        for section in SECTIONS {
            let Some(fields) = doc[section].as_object() else { continue };
            for (field, value) in fields {
                let key = format!("{section}_{field}");
                let label = format!("{} / {}", label(section), label(field));
                let spec = if let Some(value) = value.as_bool() {
                    SettingSpec::toggle(key, label, value)
                } else if let Some(default) = value.as_f64() {
                    let (min, max, step) = bounds(field, value.is_i64());
                    SettingSpec::range(key, label, min, max, step, default)
                } else {
                    continue;
                };
                let _ = r.register_setting(spec.tooltip("Takes effect after restart and only in new chunks."));
            }
        }
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id == ID
            && let Some(value) = host.setting(ID, event.key)
            && let Err(error) = save_config(&runtime::config_path(), event.key, &value)
        {
            log::warn!("Could not update Tectonic settings: {error}");
        }
    }
}
