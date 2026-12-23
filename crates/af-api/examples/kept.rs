//! Writes the files this version writes into `testdata/releases/<version>/`,
//! where every later version reads them (#1497). Run by a release's pull
//! request, once:
//!
//! ```sh
//! cargo run -p af-api --example kept
//! ```

#[path = "common/kept.rs"]
mod kept;

fn main() -> Result<(), String> {
    let testdata = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let folder = testdata.join("releases").join(env!("CARGO_PKG_VERSION"));
    // What a release wrote is never written again.
    std::fs::create_dir_all(testdata.join("releases")).map_err(|error| error.to_string())?;
    std::fs::create_dir(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    for (name, text) in kept::made(&testdata)? {
        std::fs::write(folder.join(&name), text).map_err(|error| format!("{name}: {error}"))?;
    }
    println!("{}", folder.display());
    Ok(())
}
