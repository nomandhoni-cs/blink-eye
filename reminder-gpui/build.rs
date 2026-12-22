//! Embeds every UI locale and every translated shader into the binary, so the
//! native reminder shares them with the React app without a runtime lookup.

use std::{env, fs, path::Path};

fn table(dir: &str, extension: &str, name: &str, bytes: bool) -> String {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join(dir);
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files: Vec<_> = fs::read_dir(&root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == extension))
        .collect();
    files.sort();

    let (macro_name, kind) = if bytes {
        ("include_bytes", "&[u8]")
    } else {
        ("include_str", "&str")
    };
    let mut out = format!("pub static {name}: &[(&str, {kind})] = &[\n");
    for path in files {
        let stem = path.file_stem().unwrap().to_str().unwrap();
        out += &format!("    ({stem:?}, {macro_name}!({:?})),\n", path.display().to_string());
    }
    out + "];\n"
}

/// The `"M…"` path strings and `"#rrggbb"` colours listed in a component.
fn quoted(component: &str, prefix: &str) -> Vec<String> {
    let path = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("../src/components/backgrounds")
        .join(component);
    println!("cargo:rerun-if-changed={}", path.display());
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter_map(|line| line.trim().strip_suffix("\",")?.strip_prefix('"'))
        .filter(|value| value.starts_with(prefix))
        .map(str::to_owned)
        .collect()
}

fn paths() -> String {
    let colors: Vec<String> = quoted("FreeSpirit.tsx", "#")
        .iter()
        .map(|c| c.replacen('#', "0x", 1))
        .collect();
    format!(
        "pub static BEAM_PATHS: &[&str] = &{:?};\n\
         pub static SPIRIT_PATHS: &[&str] = &{:?};\n\
         pub static SPIRIT_COLORS: &[u32] = &[{}];\n",
        quoted("BeamOfLife.tsx", "M"),
        quoted("FreeSpirit.tsx", "M"),
        colors.join(", ")
    )
}

fn main() {
    let out = env::var("OUT_DIR").unwrap();
    fs::write(
        Path::new(&out).join("locales.rs"),
        table("../src/i18n/locales", "json", "LOCALES", false),
    )
    .unwrap();
    fs::write(
        Path::new(&out).join("shaders.rs"),
        table("shaders", "spv", "SHADERS", true),
    )
    .unwrap();
    fs::write(Path::new(&out).join("paths.rs"), paths()).unwrap();
}
