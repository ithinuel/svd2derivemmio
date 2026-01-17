//! The library version of `svd2derivemmio`
//!
//! This library is for converting [CMSIS-SVD] files into Rust source code. It
//! is similar in concept to [`svd2rust`] but the generated code uses
//! [`derive-mmio`] macros.
//!
//! [CMSIS-SVD]: https://arm-software.github.io/CMSIS_5/SVD/html/index.html
//! [`svd2rust`]: https://crates.io/crates/svd2rust
//! [`derive-mmio`]: https://crates.io/crates/derive-mmio
//!
//! ## Outputs
//!
//! * Every peripheral in the SVD gets a module
//! * Every peripheral module gets a `struct PeripheralName` with one field per register
//! * You get a top-level `struct Peripherals` with one field per peripheral

use std::path::Path;

/// The ways this module can fail
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Failed to read the SVD file: {0}")]
    FileReading(std::io::Error),
    #[error("Failed to parse the SVD file: {0}")]
    Parsing(anyhow::Error),
}

/// Parses SVD files and gives access the contents as Rust source
pub struct Parser {
    device: svd_rs::Device,
}

impl Parser {
    /// Create a new parser, from an XML file
    pub fn new_from_path<P>(path: P) -> Result<Parser, Error>
    where
        P: AsRef<Path>,
    {
        let path: &Path = path.as_ref();
        log::info!("Reading SVD from {}", path.display());
        let xml = std::fs::read_to_string(path).map_err(|e| Error::FileReading(e))?;
        Self::new_from_str(xml)
    }

    /// Create a new parser, from an XML string
    pub fn new_from_str<S>(xml: S) -> Result<Parser, Error>
    where
        S: AsRef<str>,
    {
        let xml = xml.as_ref();
        log::info!("Parsing {} bytes of XML", xml.len());
        let device = svd_parser::parse(xml).map_err(|e| Error::Parsing(e))?;
        Ok(Parser { device })
    }

    /// Access the inner [`svd_rs::Device`] object.
    pub fn inner(&self) -> &svd_rs::Device {
        &self.device
    }

    /// Generate package manifest
    pub fn generate_package_manifest(&self) -> Result<String, Error> {
        log::info!("Generating package manifest...");
        let s = format!(
            r#"
[package]
name = "{device_name}"
version = "0.0.0"
edition = "2024"

[dependencies]
derive-mmio = "0.6"
        "#,
            device_name = format!("{}-pac", self.device.name.to_lowercase()),
        );
        Ok(s)
    }

    /// Generate top-level library source code
    pub fn generate_lib(&self) -> Result<String, Error> {
        log::info!("Generating library source...");
        let code = self.generate_lib_tokens()?;
        let parsed = syn::parse2(code).expect("invalid tokens?");
        let rendered = prettyplease::unparse(&parsed);
        Ok(rendered)
    }

    /// Generate top-level library source code as tokens
    pub fn generate_lib_tokens(&self) -> Result<proc_macro2::TokenStream, Error> {
        log::debug!(
            "
            Generating library as tokens..."
        );
        let device_name = if let Some(vendor) = &self.device.vendor {
            format!("{} {}", vendor, self.device.name)
        } else {
            self.device.name.clone()
        };
        let doc_comment = format!(
            "Auto-generated Peripheral Access Crate for the {}",
            device_name
        );
        let modules = self.generate_lib_module_list_tokens()?;
        let peripheral_struct = self.generate_lib_peripheral_struct()?;
        let contents = quote::quote! {
            #![doc = #doc_comment]

            #modules

            #peripheral_struct
        };

        Ok(contents)
    }

    /// Generate the peripheral structure
    pub fn generate_lib_peripheral_struct(&self) -> Result<proc_macro2::TokenStream, Error> {
        use proc_macro2::TokenStream;
        log::debug!(
            "
            Generating struct Peripherals as tokens..."
        );
        let mut inner = TokenStream::new();
        for peripheral in self.peripherals() {
            let periph_content = peripheral.field_tokens()?;
            inner.extend(periph_content);
        }
        Ok(quote::quote! {
            #[doc="Contains one MMIO handle for each peripheral in the system"]
            pub struct Peripherals {
                #inner
            }
        })
    }

    /// Generate the list of modules
    pub fn generate_lib_module_list_tokens(&self) -> Result<proc_macro2::TokenStream, Error> {
        use proc_macro2::TokenStream;
        log::debug!(
            "
            Generating module_list as tokens..."
        );
        let mut output = TokenStream::new();
        for peripheral in self.peripherals() {
            let periph_content = peripheral.module_tokens()?;
            output.extend(periph_content);
        }
        Ok(output)
    }

    /// Access to all the peripherals, in-order
    pub fn peripherals(&self) -> impl Iterator<Item = Peripheral> {
        self.device
            .peripherals
            .iter()
            .map(|p| Peripheral { inner: p.clone() })
    }
}

/// Represents one peripheral we are doing codegen for
pub struct Peripheral {
    inner: svd_rs::Peripheral,
}

impl Peripheral {
    /// Create some tokens to represent the module for this peripheral
    fn module_tokens(&self) -> Result<proc_macro2::TokenStream, Error> {
        let mod_name = self.lower_name();
        log::info!("Generating module for {}", mod_name);
        let struct_type = self.title_name();
        let mod_doc = format!("Code to handle the {} peripheral", self.name());
        let struct_doc = format!("Represents the {} peripheral", self.name());
        let contents = quote::quote! {
            #[doc=#mod_doc]
            pub mod #mod_name {

                #[doc=#struct_doc]
                #[derive(derive_mmio::Mmio)]
                #[repr(C)]
                pub struct #struct_type {
                    #[mmio(PureRead, Write, Modify)]
                    pub dummy: u32,
                }
            }
        };
        for register in self.inner.registers() {
            log::debug!("Found register {:?}", register.name);
        }
        Ok(contents)
    }

    /// Create some tokens to represent the field in the top-level Peripheral struct
    fn field_tokens(&self) -> Result<proc_macro2::TokenStream, Error> {
        let field_name = self.lower_name();
        let module_name = field_name.clone();
        let struct_type = self.title_name();
        let contents = quote::quote! {
            pub #field_name: #module_name::#struct_type,
        };
        Ok(contents)
    }

    /// Get the name of this peripheral, as it is in the SVD
    fn name(&self) -> String {
        self.inner.name.clone()
    }

    /// Get the name of this peripheral, as a `snake_case` ident
    fn lower_name(&self) -> proc_macro2::Ident {
        proc_macro2::Ident::new(
            &self.inner.name.to_lowercase(),
            proc_macro2::Span::call_site(),
        )
    }

    /// Get the name of this peripheral, as a `TitleCase` ident
    fn title_name(&self) -> proc_macro2::Ident {
        proc_macro2::Ident::new(
            &title_case(&self.inner.name),
            proc_macro2::Span::call_site(),
        )
    }
}

/// Convert a snake_case string to a TitleCase string
fn title_case(input: &str) -> String {
    let mut output = String::new();
    for part in input.split("_") {
        for (idx, ch) in part.chars().enumerate() {
            if idx == 0 {
                output.extend(ch.to_uppercase());
            } else {
                output.extend(ch.to_lowercase());
            }
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_title_case() {
        let input = "some_inpuT";
        let expected = "SomeInput";
        let output = title_case(input);
        assert_eq!(output, expected);
    }
}

// End of file
