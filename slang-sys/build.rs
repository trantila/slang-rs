use std::{env, path::PathBuf};

use bindgen::{Bindings, Formatter};

fn generate_bindings() -> Bindings {
    bindgen::Builder::default()
        .header("vendor/slang/include/slang.h")
        .clang_arg("-I./vendor/slang")
        .clang_arg("-xc++")
        .clang_arg("-std=c++17")
        .allowlist_function("slang_.*")
        .allowlist_type("slang.*")
        .allowlist_type("FileSystemContentsCallBack")
        .allowlist_type("PathKind")
        .allowlist_var("SLANG_.*")
        .with_codegen_config(
            bindgen::CodegenConfig::FUNCTIONS
                | bindgen::CodegenConfig::TYPES
                | bindgen::CodegenConfig::VARS,
        )
        .layout_tests(false)
        .vtable_generation(true)
        .derive_copy(true)
        .formatter(Formatter::Rustfmt)
        .generate()
        .expect("Failed to generate bindings")
}

fn main() {
    {
        let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
        let bindings = generate_bindings();
        bindings
            .write_to_file(out_path.join("bindings.rs"))
            .expect("Failed to write bindings to file");
    }

    #[cfg(feature = "static")]
    {
        let path = cmake::Config::new("vendor/slang")
            .define("SLANG_LIB_TYPE", "STATIC")
            .build();

        println!("cargo:rustc-link-lib=static={:?}", path.join("lib").join("slang.lib"));
    }

    #[cfg(not(feature = "static"))]
    {
        #[cfg(any(target_os = "windows"))]
        {
            use std::env;
            use std::path::PathBuf;

            let slang_dir = env::var("SLANG_DIR").map(PathBuf::from).expect("Please provide an environment variable `SLANG_DIR` that points to your slang installation.");
            println!("cargo:rustc-link-search=native={}", slang_dir.join("bin").display());
            println!("cargo:rustc-link-search=native={}", slang_dir.join("lib").display());

            println!("cargo:rustc-link-lib=static=slang");
        }
        #[cfg(target_os = "linux")]
        println!("cargo:rustc-link-lib=slang");

        #[cfg(target_os = "macos")]
        println!("cargo:rustc-link-lib=dylib=slang");
    }
}
