use std::{env, path::PathBuf};

fn main() {
    let curriculum =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../content/studio");
    println!("cargo:rerun-if-changed={}", curriculum.display());
    studio_curriculum::Pack::load(&curriculum)
        .unwrap_or_else(|err| panic!("invalid bundled curriculum: {err:#}"));
}
