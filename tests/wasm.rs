use wasm_bindgen_test::*;

#[wasm_bindgen_test]
fn test_parse() {
    let result =
        tree_sitter_c_sharp_wasm_repro::parse_c_sharp("public class Foo { void Bar() {} }");
    assert!(result.contains("class_declaration"));
}
