fn main() {
    let src_dir = std::path::Path::new("src");

    let mut c_config = cc::Build::new();
    c_config.std("c11").include(src_dir);
    c_config.define("tree_sitter_json", "brokk_tree_sitter_json");

    #[cfg(target_env = "msvc")]
    c_config.flag("-utf-8");

    let parser_path = src_dir.join("parser.c");
    c_config.file(&parser_path);
    println!("cargo:rerun-if-changed={}", parser_path.to_str().unwrap());

    c_config.compile("brokk-tree-sitter-json");

    let jsonc_parser = std::path::Path::new("jsonc/src/parser.c");
    let mut jsonc_config = cc::Build::new();
    jsonc_config.std("c11").include("jsonc/src");
    jsonc_config.define("tree_sitter_jsonc", "brokk_tree_sitter_jsonc");
    #[cfg(target_env = "msvc")]
    jsonc_config.flag("-utf-8");
    jsonc_config
        .file(jsonc_parser)
        .compile("brokk-tree-sitter-jsonc");
    println!("cargo:rerun-if-changed={}", jsonc_parser.display());
}
