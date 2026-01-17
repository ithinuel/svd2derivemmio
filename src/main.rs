//! The CLI version of `svd2derivemmio`

use std::path::Path;

/// Entry point to the program
fn main() -> anyhow::Result<()> {
    env_logger::init();
    let mut args = std::env::args_os();
    let program_name = args.next().expect("Should always have arg0?!");
    let Some(filename) = args.next() else {
        print_usage(&program_name);
    };
    let Some(out_dir) = args.next() else {
        print_usage(&program_name);
    };
    let filename = Path::new(&filename);
    let out_dir = Path::new(&out_dir);
    let src_dir = out_dir.join("src");
    let src_dir = src_dir.as_path();
    let parser = svd2derivemmio::Parser::new_from_path(&filename)?;
    std::fs::create_dir_all(out_dir)?;
    generate_package_manifest(&parser, out_dir)?;
    std::fs::create_dir_all(src_dir)?;
    generate_lib(&parser, src_dir)?;
    Ok(())
}

/// Exit the program with some help text
fn print_usage(arg0: &std::ffi::OsStr) -> ! {
    eprintln!(
        "Run as \"{} <svd-file> <output-dir>\"",
        arg0.to_string_lossy()
    );
    std::process::exit(1);
}

/// Generates a cargo package manifest (a `Cargo.toml` file)
fn generate_package_manifest(
    parser: &svd2derivemmio::Parser,
    out_dir: &Path,
) -> anyhow::Result<()> {
    let contents = parser.generate_package_manifest()?;
    let filename = out_dir.join("Cargo.toml");
    log::info!("Writing package manifest to {}", filename.display());
    std::fs::write(filename, &contents)?;
    Ok(())
}

/// Generates Rust source code
fn generate_lib(parser: &svd2derivemmio::Parser, out_dir: &Path) -> anyhow::Result<()> {
    let contents = parser.generate_lib()?;
    let filename = out_dir.join("lib.rs");
    log::info!("Writing source code to {}", filename.display());
    std::fs::write(filename, &contents)?;
    Ok(())
}

// End of file
