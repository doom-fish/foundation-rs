use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=swift-bridge");
    println!("cargo:rerun-if-env-changed=DOCS_RS");
    println!("cargo:rerun-if-env-changed=IPHONEOS_DEPLOYMENT_TARGET");
    println!("cargo:rerun-if-env-changed=SDKROOT");
    println!("cargo:rerun-if-env-changed=DEVELOPER_DIR");
    if env::var("DOCS_RS").is_ok()
        || !matches!(env::var("CARGO_CFG_TARGET_OS").as_deref(), Ok("macos" | "ios"))
    {
        return;
    }

    println!("cargo:rustc-link-lib=framework=Foundation");

    let swift_dir = "swift-bridge";
    let out_dir = env::var("OUT_DIR").unwrap();
    let swift_build_dir = format!("{out_dir}/swift-build");

    let (triple, sdk_path) = swift_target("foundation-rs");

    let mut swift_build = Command::new("swift");
    swift_build.env(
        "FOUNDATION_NETWORK",
        if env::var_os("CARGO_FEATURE_NETWORK").is_some() {
            "1"
        } else {
            "0"
        },
    );
    swift_build
        .args([
            "build",
            "-c",
            "release",
            "--triple",
            &triple,
            "--package-path",
            swift_dir,
            "--scratch-path",
            &swift_build_dir,
        ])
        .args(["--jobs", "4", "-Xswiftc", "-num-threads", "-Xswiftc", "4"]);
    if let Some(sdk) = &sdk_path {
        swift_build.args(["--sdk", sdk]);
    }
    let out = swift_build.output().expect("swift build");
    assert!(
        out.status.success(),
        "Swift build failed ({}):\n{}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let output = swift_build
        .arg("--show-bin-path")
        .output()
        .expect("failed to query the Swift product path");
    assert!(
        output.status.success(),
        "Swift product path query failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let swift_bin_dir = String::from_utf8(output.stdout).expect("Swift product path must be UTF-8");
    let swift_bin_dir = swift_bin_dir.trim();
    assert!(!swift_bin_dir.is_empty(), "Swift product path is empty");

    println!("cargo:rustc-link-search=native={swift_bin_dir}");
    println!("cargo:rustc-link-lib=static=FoundationBridge");
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    if let Ok(o) = Command::new("xcode-select").arg("-p").output() {
        if o.status.success() {
            let xcode = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let swift_lib =
                format!("{xcode}/Toolchains/XcodeDefault.xctoolchain/usr/lib/swift/macosx");
            println!("cargo:rustc-link-search=native={swift_lib}");
        }
    }
}

fn swift_target(crate_name: &str) -> (String, Option<String>) {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_abi = env::var("CARGO_CFG_TARGET_ABI").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let arch = match target_arch.as_str() {
        "x86_64" => "x86_64",
        "aarch64" => "arm64",
        other => panic!("{crate_name}: unsupported target arch '{other}'. Expected x86_64 or aarch64."),
    };
    let (triple, sdk) = match (target_os.as_str(), target_abi.as_str()) {
        ("ios", "sim") => (
            format!("{arch}-apple-ios{}-simulator", ios_deployment_target()),
            Some("iphonesimulator"),
        ),
        ("ios", _) => (format!("{arch}-apple-ios{}", ios_deployment_target()), Some("iphoneos")),
        _ => (format!("{arch}-apple-macosx"), None),
    };
    let sdk_path = sdk.map(|sdk| {
        let output = Command::new("xcrun")
            .args(["--sdk", sdk, "--show-sdk-path"])
            .output()
            .expect("failed to run xcrun");
        assert!(output.status.success(), "xcrun could not find the {sdk} SDK");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    });
    (triple, sdk_path)
}

fn ios_deployment_target() -> String {
    env::var("IPHONEOS_DEPLOYMENT_TARGET").unwrap_or_else(|_| "26.0".into())
}
