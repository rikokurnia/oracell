use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=c/oracell_secp256k1.c");
    println!("cargo:rerun-if-changed=c/freestanding/string.h");
    println!("cargo:rerun-if-changed=c/freestanding/stdlib.h");
    println!("cargo:rerun-if-changed=vendor/secp256k1/src/secp256k1.c");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let vendor_dir = manifest_dir.join("vendor/secp256k1");
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();

    let mut build = cc::Build::new();
    build
        .file(vendor_dir.join("src/precomputed_ecmult.c"))
        .file(vendor_dir.join("src/precomputed_ecmult_gen.c"))
        .file(manifest_dir.join("c/oracell_secp256k1.c"))
        .include(vendor_dir.join("include"))
        .include(vendor_dir.join("src"))
        .define("USE_EXTERNAL_DEFAULT_CALLBACKS", None)
        .define("ECMULT_WINDOW_SIZE", Some("6"))
        .define("ECMULT_GEN_PREC_BITS", Some("4"))
        .define("ENABLE_MODULE_SCHNORRSIG", None)
        .define("ENABLE_MODULE_EXTRAKEYS", None)
        .flag_if_supported("-Wno-unused-function")
        .flag_if_supported("-Wno-nonnull-compare");

    if target_arch == "riscv64" {
        let clang = env::var("CLANG").unwrap_or_else(|_| "clang".to_string());
        let clang_inc = Command::new(&clang)
            .arg("-print-file-name=include")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        build
            .compiler(&clang)
            .no_default_flags(true)
            .flag("--target=riscv64-unknown-elf")
            .flag("-march=rv64imc_zba_zbb_zbc_zbs")
            .flag("-Os")
            .flag("-fno-asynchronous-unwind-tables")
            .flag("-fno-unwind-tables")
            .flag("-fdata-sections")
            .flag("-ffunction-sections")
            .flag("-nostdinc")
            .include(manifest_dir.join("c/freestanding"));

        if let Some(inc) = clang_inc {
            build.flag("-isystem").flag(inc);
        }
    } else {
        build.opt_level(2);
    }

    build.compile("oracell_secp256k1");
}
