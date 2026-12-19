fn main() {
    let cfg = slint_build::CompilerConfiguration::new().with_style("cupertino".into());
    slint_build::compile_with_config(".", cfg).expect("Slint build failed");
}
