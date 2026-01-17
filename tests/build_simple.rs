//! Testing code generation from data/example.svd

static EXAMPLE_SVD: &str = include_str!("data/example.svd");

static EXAMPLE_MANIFEST: &str = include_str!("data/Cargo.toml");

static EXAMPLE_LIB: &str = include_str!("data/src/lib.rs");

#[test]
fn check_example_svd_manifest() {
    let parser = svd2derivemmio::Parser::new_from_str(EXAMPLE_SVD).expect("parsing example SVD");
    let manifest = parser.generate_package_manifest().expect("generating manifest");
    if overwrite() {
        std::fs::write("tests/data/Cargo.toml", &manifest).expect("overwriting output");
    }
    assert_eq!(manifest, EXAMPLE_MANIFEST);
}

#[test]
fn check_example_lib() {
    let parser = svd2derivemmio::Parser::new_from_str(EXAMPLE_SVD).expect("parsing example SVD");
    let example_lib = parser.generate_lib().expect("generating example_lib");
    if overwrite() {
        std::fs::write("tests/data/src/lib.rs", &example_lib).expect("overwriting output");
    }
    assert_eq!(example_lib, EXAMPLE_LIB);
}

#[test]
fn check_overwriting() {
    if overwrite() {
        panic!("Run again without OVERWRITE_OUTPUT=1, to check your new output files.");
    }
}

fn overwrite() -> bool {
    std::env::var("OVERWRITE_OUTPUT").as_deref() == Ok("1")
}
