use embed_manifest::{embed_manifest, new_manifest};
use serde_json::{Map, Value};
use std::{collections::HashMap, env, fmt::Write, fs, path::PathBuf};

const TOKENS: &str = "design/tokens.json";
const LOCALES: &str = "locales";
const ICON: &str = "assets/icon.ico";
const ENTRY: &str = "ui/main.slint";

fn hex_color(value: &str) -> String {
    let Some(inner) = value.strip_prefix("rgba(").and_then(|rest| rest.strip_suffix(')')) else {
        return value.to_string();
    };
    let parts: Vec<f64> = inner.split(',').map(|part| part.trim().parse().expect("rgba channel")).collect();
    let alpha = (parts[3] * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}{alpha:02x}", parts[0] as u8, parts[1] as u8, parts[2] as u8)
}

fn first_family(value: &str) -> String {
    value.split(',').next().unwrap_or_default().trim().trim_matches('"').to_string()
}

fn duration(value: &str) -> String {
    format!("{}ms", (value.trim_end_matches('s').parse::<f64>().expect("seconds") * 1000.0).round())
}

fn shadow_layer(value: &str) -> (String, String, String) {
    let last = value.rsplit(',').next().unwrap_or(value).trim();
    let parts: Vec<&str> = last.split_whitespace().collect();
    let color = parts.last().expect("shadow color").trim_matches(|c| c == '{' || c == '}').replace("color.", "color-");
    (parts[1].to_string(), parts[2].to_string(), color)
}

fn palette(tokens: &Map<String, Value>) -> String {
    let dark = tokens["dark"]["color"].as_object().expect("dark colors");
    let mut out = String::from("export global Theme {\n    in-out property <bool> dark;\n");
    for (group, entries) in tokens.iter().filter(|(group, _)| *group != "dark") {
        for (key, value) in entries.as_object().expect("token group") {
            let value = value.as_str().expect("token value");
            let name = format!("{group}-{key}");
            let line = match group.as_str() {
                "color" => match dark.get(key).and_then(Value::as_str) {
                    Some(night) => format!("out property <color> {name}: root.dark ? {} : {};", hex_color(night), hex_color(value)),
                    None => format!("out property <color> {name}: {};", hex_color(value)),
                },
                "font" => format!("out property <string> {name}: \"{}\";", first_family(value)),
                "motion" => format!("out property <duration> {name}: {};", duration(value)),
                "shadow" => {
                    let (offset, blur, color) = shadow_layer(value);
                    format!(
                        "out property <length> {name}-offset: {offset};\n    out property <length> {name}-blur: {blur};\n    out property <color> {name}-color: root.{color};"
                    )
                }
                _ if value.ends_with("px") => format!("out property <length> {name}: {value};"),
                _ => continue,
            };
            writeln!(out, "    {line}").expect("palette line");
        }
    }
    out.push_str("}\n");
    out
}

fn locales(root: &str) -> String {
    let mut entries = Vec::new();
    for language in fs::read_dir(root).expect("locales folder").map(|entry| entry.expect("locale").path()) {
        for file in fs::read_dir(&language).expect("locale folder").map(|entry| entry.expect("namespace").path()) {
            let path = fs::canonicalize(&file).expect("namespace path");
            entries.push(format!(
                "    ({:?}, {:?}, include_str!({:?})),",
                language.file_name().expect("language").to_string_lossy(),
                file.file_stem().expect("namespace").to_string_lossy(),
                path.to_string_lossy()
            ));
        }
    }
    format!("pub const LOCALES: &[(&str, &str, &str)] = &[\n{}\n];\n", entries.join("\n"))
}

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    println!("cargo:rerun-if-changed={TOKENS}");
    println!("cargo:rerun-if-changed={LOCALES}");
    let tokens: Value = serde_json::from_str(&fs::read_to_string(TOKENS).expect("tokens.json")).expect("tokens.json is JSON");
    fs::write(out.join("theme.slint"), palette(tokens.as_object().expect("token groups"))).expect("theme.slint");
    fs::write(out.join("locales.rs"), locales(LOCALES)).expect("locales.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_manifest(new_manifest("OfficeGo")).expect("the Windows manifest is embedded");
        winresource::WindowsResource::new().set_icon(ICON).compile().expect("the Windows icon is embedded");
    }
    let config = slint_build::CompilerConfiguration::new()
        .with_include_paths(vec![out])
        .with_library_paths(HashMap::from([("lucide".to_string(), PathBuf::from(lucide_slint::lib()))]));
    slint_build::compile_with_config(ENTRY, config).expect("the Slint UI compiles");
}
