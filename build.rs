fn main() {
    let emit_debug_info = std::env::var("PROFILE").as_deref() == Ok("debug");
    let config = slint_build::CompilerConfiguration::new()
        .with_style("native".into())
        .with_debug_info(emit_debug_info);
    slint_build::compile_with_config("ui/app.slint", config)
        .expect("failed to compile ui/app.slint with native style");
}
