//! Linker configuration for the Hatboo CLI binaries.
//!
//! Native C code in the dependency tree (llama.cpp) carries directives for the
//! legacy msvcrt import library. Linking it next to the UCRT duplicates CRT
//! symbols, which used to be hidden with /FORCE:MULTIPLE. Excluding it is safe:
//! the two legacy stdio aliases it referenced are provided by the hatboo
//! library (see `msvcrt_compat` in its lib.rs).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" || target_env != "msvc" {
        return;
    }

    for arg in [
        "/NODEFAULTLIB:MSVCRT",
        "/NODEFAULTLIB:OLDNAMES",
        // Expected: llama.cpp imports the aliases the hatboo library defines.
        "/IGNORE:4217",
    ] {
        println!("cargo:rustc-link-arg={arg}");
    }
}
