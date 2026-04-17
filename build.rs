fn main() {
    let mut config = slint_build::CompilerConfiguration::new();
    let target = std::env::var("TARGET").unwrap();
    if target.contains("android") || target.contains("wasm32") {
        config = config.with_bundled_translations(concat!(env!("CARGO_MANIFEST_DIR"), "/lang/"));
    }
    slint_build::compile_with_config("slint_ui/home.slint", config).unwrap();
}
