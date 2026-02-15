use std::fs;
fn main() {
    let scss_dir = "assets/scss";
    let css_dir = "assets/css";
    fs::create_dir_all(css_dir).expect("Failed to create CSS directory");
    let scss_files = vec![
        ("style.scss", "style.css"),
        ("admin.scss", "admin.css"),
    ];
    for (input_name, output_name) in scss_files {
        let input_path = format!("{}/{}", scss_dir, input_name);
        let output_path = format!("{}/{}", css_dir, output_name);
        println!("cargo:rerun-if-changed={}", input_path);
        println!("cargo:rerun-if-changed={}", scss_dir);
        compile_scss(&input_path, &output_path);
    }
}
fn compile_scss(input: &str, output: &str) {
    let css = grass::from_path(
        input,
        &grass::Options::default()
            .style(grass::OutputStyle::Compressed)
    ).unwrap_or_else(|e| panic!("Failed to compile {}: {}", input, e));
    fs::write(output, css)
        .unwrap_or_else(|e| panic!("Failed to write {}: {}", output, e));
}
