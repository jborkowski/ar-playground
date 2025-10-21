use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    // Note: Due to how clang-sys works, LIBCLANG_PATH must be set BEFORE running cargo
    // The Makefile handles this automatically, or you can set it manually:
    //   export LIBCLANG_PATH=/opt/homebrew/opt/llvm/lib && cargo build

    // Try to detect and warn if LIBCLANG_PATH is not set
    if env::var("LIBCLANG_PATH").is_err() {
        eprintln!("\n⚠️  WARNING: LIBCLANG_PATH not set!");
        eprintln!("Bindgen requires libclang to generate Rust bindings from C headers.");
        eprintln!("\nTo fix this:");
        eprintln!("  Option 1 (Recommended): Use the Makefile");
        eprintln!("    make build");
        eprintln!("\n  Option 2: Set LIBCLANG_PATH manually");
        eprintln!("    export LIBCLANG_PATH=/opt/homebrew/opt/llvm/lib");
        eprintln!("    cargo build");
        eprintln!("\n  Option 3: Install LLVM if not installed");
        eprintln!("    brew install llvm");
        eprintln!();

        // Try to detect LLVM and provide helpful message
        let llvm_path = "/opt/homebrew/opt/llvm/lib";
        if Path::new(llvm_path).join("libclang.dylib").exists() {
            eprintln!("✓ Found libclang at: {}", llvm_path);
            eprintln!("  Run: export LIBCLANG_PATH={}", llvm_path);
        } else {
            eprintln!("✗ libclang not found at expected location: {}", llvm_path);
        }
        eprintln!();
    }

    let xreal_driver_path = "xrealmacdriver";
    let xreal_build_path = format!("{}/build", xreal_driver_path);

    // Check if submodules need initialization
    let fusion_path = format!("{}/interface_lib/modules/Fusion", xreal_driver_path);
    if !Path::new(&fusion_path).join("Fusion").exists() {
        println!("cargo:warning=Initializing git submodules...");
        let status = Command::new("git")
            .args(&["submodule", "update", "--init", "--recursive"])
            .status()
            .expect("Failed to initialize git submodules");

        if !status.success() {
            panic!("Failed to initialize git submodules");
        }
    }

    // Build xrealmacdriver if not already built
    let xreal_lib_path = format!("{}/interface_lib/libxrealAirLibrary.a", xreal_build_path);
    if !Path::new(&xreal_lib_path).exists() {
        println!("cargo:warning=Building xrealmacdriver C library...");

        // Create build directory
        std::fs::create_dir_all(&xreal_build_path)
            .expect("Failed to create build directory");

        // Run cmake with static library configuration
        let cmake_status = Command::new("cmake")
            .current_dir(&xreal_build_path)
            .arg("..")
            .arg("-DBUILD_SHARED_LIBS=OFF")  // Force static libraries
            .status()
            .expect("Failed to run cmake. Install with: brew install cmake");

        if !cmake_status.success() {
            panic!("CMake configuration failed");
        }

        // Run make
        let make_status = Command::new("make")
            .current_dir(&xreal_build_path)
            .status()
            .expect("Failed to run make");

        if !make_status.success() {
            panic!("Make build failed");
        }

        println!("cargo:warning=xrealmacdriver built successfully");
    }

    // Tell cargo to rebuild if xrealmacdriver source changes
    println!("cargo:rerun-if-changed={}/interface_lib/src", xreal_driver_path);
    println!("cargo:rerun-if-changed={}/interface_lib/include", xreal_driver_path);

    // Tell cargo to link against the xreal library
    println!("cargo:rustc-link-search=native={}/interface_lib", xreal_build_path);
    println!("cargo:rustc-link-lib=static=xrealAirLibrary");

    // Link against Fusion library
    println!("cargo:rustc-link-search=native={}/interface_lib/modules/Fusion/Fusion", xreal_build_path);
    println!("cargo:rustc-link-lib=static=Fusion");

    // Link against HID API statically
    println!("cargo:rustc-link-search=native={}/interface_lib/modules/hidapi/src/mac", xreal_build_path);
    println!("cargo:rustc-link-lib=static=hidapi");

    // Link against json-c statically (Homebrew library on macOS)
    println!("cargo:rustc-link-search=native=/opt/homebrew/opt/json-c/lib");
    println!("cargo:rustc-link-lib=static=json-c");

    // Link against macOS frameworks needed by hidapi
    println!("cargo:rustc-link-lib=framework=IOKit");
    println!("cargo:rustc-link-lib=framework=CoreFoundation");
    println!("cargo:rustc-link-lib=framework=AppKit");

    // Link against frameworks needed for virtual display support
    println!("cargo:rustc-link-lib=framework=CoreGraphics");
    println!("cargo:rustc-link-lib=framework=CoreVideo");
    println!("cargo:rustc-link-lib=framework=IOSurface");

    // Link against frameworks needed for window management
    println!("cargo:rustc-link-lib=framework=ApplicationServices");
    println!("cargo:rustc-link-lib=framework=Carbon");

    // Note: No rpaths needed since everything is statically linked

    // Tell cargo to invalidate the built crate whenever the wrapper changes
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=virtual_display.h");

    // Get macOS SDK path for system frameworks
    let sdk_path = Command::new("xcrun")
        .args(&["--sdk", "macosx", "--show-sdk-path"])
        .output()
        .expect("Failed to get macOS SDK path")
        .stdout;
    let sdk_path = String::from_utf8(sdk_path)
        .expect("Invalid UTF-8 in SDK path")
        .trim()
        .to_string();

    // Generate bindings
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg(format!("-I{}/interface_lib/include", xreal_driver_path))
        .clang_arg(format!("-I{}/interface_lib/modules/Fusion/Fusion", xreal_driver_path))
        .clang_arg(format!("-I{}/System/Library/Frameworks", sdk_path))
        .clang_arg("-F/System/Library/Frameworks")
        .clang_arg("-F/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk/System/Library/Frameworks")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    // Write the bindings to the $OUT_DIR/bindings.rs file.
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
