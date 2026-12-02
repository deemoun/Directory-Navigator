fn main() {
    println!("cargo:rerun-if-changed=packaging/icons/dn.res");
    if std::env::var("TARGET").is_ok_and(|target| target.ends_with("windows-msvc")) {
        let resource = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
            .join("packaging/icons/dn.res");
        println!("cargo:rustc-link-arg-bin=dn={}", resource.display());
    }
}
