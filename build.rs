use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.ico");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=payload.txt");
    for var in ["WINRUST_DEV_BUILD", "WINRUST_DEV_SHA", "WINRUST_DEV_RUN_ID", "WINRUST_DEV_RUN_NUMBER", "CARGO_CFG_TARGET_ARCH"] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    let out_dir = Path::new(&env::var("OUT_DIR").unwrap()).to_path_buf();
    // GitHub release tags identify the distribution. The Cargo version belongs to upstream WinRust.
    println!("cargo:rerun-if-env-changed=WINRUST_RELEASE_TAG");
    let tag = env::var("WINRUST_RELEASE_TAG").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_owned());
    let version = tag.strip_prefix('v').unwrap_or(&tag);
    let fields: Vec<_> = version.split('.').map(|s| s.parse::<u16>().expect("expected a numeric Windows version")).collect();
    let [major, minor, patch] = fields[..] else { panic!("expected a release tag like 0.5.5 or v0.5.5") };
    assert_eq!(version, format!("{major}.{minor}.{patch}"), "expected a canonical release version");
    let header = format!("#define WR_VERSION {major},{minor},{patch},0\n#define WR_VERSION_TEXT \"{version}.0\"\n");
    fs::write(out_dir.join("installer-version.h"), header).unwrap();
    embed_resource::compile("app.rc", embed_resource::NONE).manifest_required().unwrap();

    let dev_meta = embedded_dev_meta(
        env::var("WINRUST_DEV_BUILD").ok().as_deref(),
        env::var("WINRUST_DEV_SHA").ok().as_deref(),
        env::var("WINRUST_DEV_RUN_ID").ok().as_deref(),
        env::var("WINRUST_DEV_RUN_NUMBER").ok().as_deref(),
        env::var("CARGO_CFG_TARGET_ARCH").ok().as_deref(),
        &format!("v{}", env!("CARGO_PKG_VERSION")),
    );
    let dev_rs = match dev_meta {
        Some(text) => format!("pub(crate) const EMBEDDED_DEV_BUILD: Option<&str> = Some({text:?});\n"),
        None => "pub(crate) const EMBEDDED_DEV_BUILD: Option<&str> = None;\n".to_string(),
    };
    fs::write(out_dir.join("dev_build.rs"), dev_rs).unwrap();

    // payload.txt -> `static PAYLOAD: [(&str, &[u8]); N]` with every listed exe from payload\ embedded. Not a `const`: each
    // use of one may carry its own copy, and with ThinLTO the installer held every exe three times (139 MB instead of 47).
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let is_x64 = env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64");
    let list = fs::read_to_string(Path::new(&root).join("payload.txt")).expect("payload.txt");
    let names: Vec<&str> = list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| {
        let (name, src) = l.split_once('=')?;
        if src.trim().ends_with("[x64]") && !is_x64 {
            return None;
        }
        Some(name.trim())
    }).collect();
    let mut code = format!("pub(crate) static PAYLOAD: [(&str, &[u8]); {}] = [\n", names.len());
    for n in &names {
        let p = Path::new(&root).join("payload").join(n);
        assert!(p.is_file(), r"payload\{n} is missing: run scripts\build-all.ps1 (or scripts\build-plugins.ps1) first");
        println!("cargo:rerun-if-changed={}", p.display());
        code += &format!("    ({n:?}, include_bytes!({:?})),\n", p.display().to_string());
    }
    fs::write(out_dir.join("payload.rs"), code + "];\n").unwrap();
}

/// Strictly validates CI-supplied main-push developer build metadata.
/// Stable releases, PR builds, forks, and ordinary local builds always produce `None`.
fn embedded_dev_meta(
    flag: Option<&str>,
    sha: Option<&str>,
    run_id: Option<&str>,
    run_number: Option<&str>,
    target_arch: Option<&str>,
    version: &str,
) -> Option<String> {
    if flag != Some("1") { return None; }
    let sha = sha?.trim();
    if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    let run_id = run_id?.trim().parse::<u64>().ok().filter(|&n| n > 0)?;
    let run_number = run_number?.trim().parse::<u64>().ok().filter(|&n| n > 0)?;
    let arch = match target_arch? {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        _ => return None,
    };
    let ver = version.trim();
    if ver.is_empty() { return None; }
    Some(format!(
        "commit={}\nrun_id={run_id}\nrun_number={run_number}\narch={arch}\nversion={ver}\n",
        sha.to_ascii_lowercase()
    ))
}
