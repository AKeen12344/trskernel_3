//! Make the `cfg` flags from the options in `config/*.rs`, and tell the
//! crate which `config.rs` to include. This reads only the simple forms those
//! files use, and stops at any other.
//!
//! `TRS_CONFIG_RS_FILE` names a replacement for `config.rs`, for test variants.

use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};

type Defines = BTreeMap<String, i64>;

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../config");
    let config =
        env::var_os("TRS_CONFIG_RS_FILE").map_or_else(|| root.join("config.rs"), PathBuf::from);
    println!("cargo:rerun-if-env-changed=TRS_CONFIG_RS_FILE");
    println!("cargo:rustc-env=TRS_CONFIG_RS={}", config.display());

    let riscv = env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "riscv32";
    let mut defines = Defines::new();
    read(&config, riscv, &mut defines);
    for name in ["config_func.rs", "config_tm.rs", "config_device.rs"] {
        read(&root.join(name), riscv, &mut defines);
    }

    // Every name the code can test must be declared to the compiler
    let (mut known, mut on) = (Vec::new(), Vec::new());
    for (name, value) in &defines {
        let flag = name.to_lowercase();
        if ["USE_", "CHK_", "TM_COM_", "DEVCNF_USE_"]
            .iter()
            .any(|p| name.starts_with(p))
        {
            println!("cargo:rustc-check-cfg=cfg({flag})");
            known.push(flag.clone());
            if *value != 0 {
                println!("cargo:rustc-cfg={flag}");
                on.push(flag);
            }
        }
    }
    // Read as DEP_TRS_CONFIG_KNOWN and DEP_TRS_CONFIG_ON
    println!("cargo:known={}", known.join(","));
    println!("cargo:on={}", on.join(","));
}

fn read(path: &Path, riscv: bool, defines: &mut Defines) {
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    // Whether the #[cfg] above the next constant holds
    let mut live = true;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        match line {
            r#"#[cfg(target_arch = "riscv32")]"# => live = riscv,
            r#"#[cfg(not(target_arch = "riscv32"))]"# => live = !riscv,
            _ => {
                let (name, value) = constant(line)
                    .unwrap_or_else(|| panic!("{}: cannot read `{line}`", path.display()));
                if live {
                    defines.insert(name.into(), value);
                }
                live = true;
            }
        }
    }
}

/// `pub const NAME: i32 = value;` or the same with `bool`.
fn constant(line: &str) -> Option<(&str, i64)> {
    let (name, rest) = line.strip_prefix("pub const ")?.split_once(':')?;
    let (_, value) = rest.strip_suffix(';')?.split_once('=')?;
    let value = match value.trim() {
        "true" => 1,
        "false" => 0,
        text => text
            .split('*')
            .map(|part| part.trim().parse::<i64>().ok())
            .product::<Option<i64>>()?,
    };
    Some((name, value))
}
