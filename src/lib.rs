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
//! * Every peripheral module gets:
//!    * a `struct Foo` representing ownership of peripheral 'Foo'
//!    * a `struct FooRegs` representing the memory layout of the registers in the peripheral
//!    * a `struct MmioFooRegs` representing an MMIO-safe borrow of the peripheral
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

fn stringify_from_xmldata(input: &str) -> String {
    input.lines().map(|l| format!(" {}", l.trim_start())).map(|l| l.replace("\\n", "\n")).collect()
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
        let xml = std::fs::read_to_string(path).map_err(Error::FileReading)?;
        Self::new_from_str(xml)
    }

    /// Create a new parser, from an XML string
    pub fn new_from_str<S>(xml: S) -> Result<Parser, Error>
    where
        S: AsRef<str>,
    {
        let xml = xml.as_ref();
        log::info!("Parsing {} bytes of XML", xml.len());
        let device = svd_parser::parse(xml).map_err(Error::Parsing)?;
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
description = "Auto-generated PAC for {device_name}, built with svd2derivemmio"
edition = "2024"
name = "{device_name_lower}-pac"
version = "0.0.0"

[dependencies]
derive-mmio = "0.6"
"#,
            device_name = self.device.name,
            device_name_lower = self.device.name.to_lowercase(),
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
        log::debug!("Generating library as tokens...");
        let device_name = if let Some(vendor) = &self.device.vendor {
            format!("{} {}", vendor, self.device.name)
        } else {
            self.device.name.clone()
        };

        // Discard XML spacing & indentation, then convert escaped newlines to actual newline
        // characters
        let trimed: String = stringify_from_xmldata(self.device.license_text.as_deref().unwrap_or_default());
        let license_lines = trimed.lines();
        let doc_comment = format!(" Auto-generated Peripheral Access Crate for the {}", device_name);
        let peripheral_struct = self.generate_lib_peripheral_struct()?;
        let modules = self.generate_lib_module_list_tokens()?;
        let contents = quote::quote! {
            #![doc = #doc_comment]
            #![doc = ""]
            #![doc = " ## Licence"]
            #![doc = ""]
            #![doc = " ```text"]
            #(
                #![doc = #license_lines]
            )*
            #![doc = " ```"]

            #peripheral_struct

            #modules
        };

        Ok(contents)
    }

    /// Generate the peripheral structure
    pub fn generate_lib_peripheral_struct(&self) -> Result<proc_macro2::TokenStream, Error> {
        use proc_macro2::TokenStream;
        log::debug!("Generating struct Peripherals as tokens...");
        let mut fields = TokenStream::new();
        for peripheral in self.peripherals() {
            let field_tokens = peripheral.field_tokens()?;
            fields.extend(field_tokens);
        }
        let mut initialisers = TokenStream::new();
        for peripheral in self.peripherals() {
            let initialiser_tokens = peripheral.initialiser_tokens()?;
            initialisers.extend(initialiser_tokens);
        }
        Ok(quote::quote! {
            /// Contains one owned object for each peripheral in the system
            pub struct Peripherals {
                #fields
            }

            static TAKEN: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

            #[doc(hidden)]
            pub fn _test_reset() {
                TAKEN.store(false, core::sync::atomic::Ordering::Relaxed);
            }

            impl Peripherals {
                /// Create the structure
                ///
                /// **Note:** Only call this function once. It will panic if you call it a second time.
                pub fn new() -> Peripherals {
                    // this is a crude attempt to do an atomic compare-and-swap, without needing the CPU to implement
                    // compare and swap operations. Technically we should use either a CAS operation, or use portable_atomic
                    // to simulate them, but that seems overkill for a function you should call precisely once at start-up.
                    if !TAKEN.load(core::sync::atomic::Ordering::Relaxed) {
                        TAKEN.store(true, core::sync::atomic::Ordering::Relaxed);
                        Peripherals {
                            #initialisers
                        }
                    } else {
                        panic!("Peripherals taken twice")
                    }
                }
            }

            impl core::default::Default for Peripherals {
                fn default() -> Peripherals {
                    Peripherals::new()
                }
            }
        })
    }

    /// Generate the list of modules
    pub fn generate_lib_module_list_tokens(&self) -> Result<proc_macro2::TokenStream, Error> {
        use proc_macro2::TokenStream;
        log::debug!("Generating module_list as tokens...");
        let mut output = TokenStream::new();
        for peripheral in self.peripherals() {
            let periph_content = peripheral.module_tokens()?;
            output.extend(periph_content);
        }
        Ok(output)
    }

    /// Access to all the peripherals, in-order
    pub fn peripherals(&self) -> impl Iterator<Item = Peripheral> {
        self.device.peripherals.iter().map(|p| Peripheral { inner: p.clone() })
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
        log::info!("Generating derived module for {}", mod_name);

        let mod_doc = if let Some(desc) = &self.inner.description {
            log::info!("Found description for {mod_name}: {desc:?}");
            let lines = stringify_from_xmldata(desc);
            let lines = lines.lines();
            quote::quote! {
                #(
                    #[doc=#lines]
                )*
            }
        } else {
            let mut desc = format!(" Code to handle the {} peripheral", self.name());
            if let Some(derive_from) = self.inner.derived_from.as_ref() {
                let derive_from_module = Self::lower_name_with(derive_from);
                desc.push_str(&format!(". See [{0}]", derive_from_module))
            }
            quote::quote! {
                #[doc=#desc]
            }
        };
        let ownership_snippet = self.ownership_tokens(self.inner.derived_from.as_ref().map(String::as_ref))?;

        Ok(if self.inner.derived_from.is_some() {
            quote::quote! {
                #mod_doc
                pub mod #mod_name {
                    #ownership_snippet
                }
            }
        } else {
            let regs_snippet = self.peripheral_registers_tokens()?;
            quote::quote! {
                #mod_doc
                pub mod #mod_name {
                    #regs_snippet

                    #ownership_snippet
                }
            }
        })
    }

    /// Code-gen of the peripheral’s register block
    fn peripheral_registers_tokens(&self) -> Result<proc_macro2::TokenStream, Error> {
        let mod_name = self.lower_name();
        log::info!("Generating non-derived module for {}", mod_name);
        let registers_struct = self.registers_struct_name();
        let registers_struct_doc = format!(" Defines the registers of the {} peripheral", self.name());
        let mmio_struct = self.mmio_struct_name();
        let mmio_trait = self.mmio_trait_name();

        let contents = quote::quote! {
            #[doc=#registers_struct_doc]
            #[derive(derive_mmio::Mmio)]
            #[repr(C)]
            pub struct #registers_struct {
                #[mmio(PureRead, Write, Modify)]
                pub dummy: u32,
            }

            pub trait #mmio_trait {
                /// Borrow the registers in this peripheral
                ///
                /// The value returned here has methods for accessing the registers of the
                /// peripheral. We cannot simply [`Deref`] to that type because we do not
                /// hold a value of that type (we are a zero-sized type) and we cannot
                /// [`Deref`] to a temporary variable we've just created.
                ///
                /// So if you call this method you get a non-zero sized type that holds the
                /// base address, and it has all the read, write and modify methods for
                /// every register in this peripheral.
                ///
                /// [`Deref`]: core::ops::Deref
                fn as_mmio(&mut self) -> #mmio_struct<'_>;
            }
        };
        Ok(contents)
    }

    fn ownership_tokens(&self, derive_from: Option<&str>) -> Result<proc_macro2::TokenStream, Error> {
        let ownership_struct = self.owned_struct_name();
        let ownership_struct_doc = format!(" Represents ownership of the {} peripheral", self.name());
        let base_address = hex_literal(self.inner.base_address as u32);

        let (target_trait, target_mmio_struct, target_reg_struct) = derive_from
            .map(|other_type| {
                let (other_module, other_mmio_trait, other_mmio_struct, other_registers_struct) =
                    self.other_mmio_struct_name(other_type);
                (
                    quote::quote! { super::#other_module::#other_mmio_trait },
                    quote::quote! { super::#other_module::#other_mmio_struct },
                    quote::quote! { super::#other_module::#other_registers_struct },
                )
            })
            .unwrap_or_else(|| {
                let registers_struct = self.registers_struct_name();
                let mmio_struct = self.mmio_struct_name();
                let mmio_trait = self.mmio_trait_name();
                (
                    quote::quote! { #mmio_trait },
                    quote::quote! { #mmio_struct },
                    quote::quote! { #registers_struct },
                )
            });
        let mut target_trait_withoutspaces = format!("{target_trait}");
        target_trait_withoutspaces.retain(|c| !c.is_whitespace());
        let doc_trait_reference =
            format!(" You must call [`as_mmio()`]({target_trait_withoutspaces}::as_mmio) to access its registers.");

        let contents = quote::quote! {
           #[doc=#ownership_struct_doc]
           #[doc=""]
           #[doc=#doc_trait_reference]
           pub struct #ownership_struct { _hidden: () }

           impl #target_trait for #ownership_struct {
               fn as_mmio(&mut self) -> #target_mmio_struct<'_> {
                   // Safety: caller handles invariants
                   unsafe { #target_reg_struct::new_mmio_at(#base_address as _) }
               }
           }

           impl #ownership_struct {
               /// Create a new instance representing ownership of this peripheral
               ///
               /// # Safety
               ///
               /// Do not create multiple objects unless you have taken precautions to
               /// ensure you do not perform read/write/modify races on any of its
               /// registers.
               pub unsafe fn new() -> Self {
                   Self { _hidden: () }
               }
           }
        };
        Ok(contents)
    }

    /// Create some tokens to represent the field in the top-level Peripheral struct
    fn field_tokens(&self) -> Result<proc_macro2::TokenStream, Error> {
        let field_name = self.lower_name();
        let module_name = field_name.clone();
        let struct_type = self.owned_struct_name();
        let contents = quote::quote! {
            pub #field_name: #module_name::#struct_type,
        };
        Ok(contents)
    }

    /// Create some tokens for initialising a top-level Peripheral struct
    fn initialiser_tokens(&self) -> Result<proc_macro2::TokenStream, Error> {
        let field_name = self.lower_name();
        let module_name = field_name.clone();
        let struct_type = self.owned_struct_name();
        let contents = quote::quote! {
            #field_name: unsafe { #module_name::#struct_type::new() },
        };
        Ok(contents)
    }

    /// Get the name of this peripheral, as it is in the SVD
    fn name(&self) -> String {
        self.inner.name.clone()
    }

    /// Get the name of this peripheral, as a `snake_case` ident
    fn lower_name_with(name: &str) -> proc_macro2::Ident {
        proc_macro2::Ident::new(&name.to_lowercase(), proc_macro2::Span::call_site())
    }

    /// Get the name of this peripheral, as a `snake_case` ident
    fn lower_name(&self) -> proc_macro2::Ident {
        Self::lower_name_with(&self.inner.name)
    }

    /// Get the name of this peripheral, as a `TitleCase` ident
    ///
    /// Lets you add a prefix (use "" if you don't want one)
    fn title_name_with(name: &str, prefix: &str, suffix: &str) -> proc_macro2::Ident {
        let name = format!("{}{}{}", prefix, title_case(name), suffix);
        proc_macro2::Ident::new(&name, proc_macro2::Span::call_site())
    }

    /// Get the name of this peripheral, as a `TitleCase` ident
    ///
    /// Lets you add a prefix (use "" if you don't want one)
    fn title_name(&self, prefix: &str, suffix: &str) -> proc_macro2::Ident {
        Self::title_name_with(&self.inner.name, prefix, suffix)
    }

    fn owned_struct_name(&self) -> proc_macro2::Ident {
        self.title_name("", "")
    }

    fn mmio_struct_name(&self) -> proc_macro2::Ident {
        // this name is fixed by the derive_mmio macros to be the
        // `registers_struct_name()` name with "Mmio" on the front
        self.title_name("Mmio", "Regs")
    }

    fn mmio_trait_name(&self) -> proc_macro2::Ident {
        self.title_name("Mmio", "Trait")
    }

    fn other_mmio_struct_name(
        &self,
        other_module: &str,
    ) -> (
        proc_macro2::Ident,
        proc_macro2::Ident,
        proc_macro2::Ident,
        proc_macro2::Ident,
    ) {
        // this name is fixed by the derive_mmio macros to be the
        // `registers_struct_name()` name with "Mmio" on the front
        (
            Self::lower_name_with(other_module),
            Self::title_name_with(other_module, "Mmio", "Trait"),
            Self::title_name_with(other_module, "Mmio", "Regs"),
            Self::title_name_with(other_module, "", "Regs"),
        )
    }

    fn registers_struct_name(&self) -> proc_macro2::Ident {
        self.title_name("", "Regs")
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

/// Create a hexadecimal integer literal
fn hex_literal(value: u32) -> proc_macro2::Literal {
    // we have to format it as a string first
    let s = format!("0x{value:08x}");
    // then convert it to a literal
    <proc_macro2::Literal as std::str::FromStr>::from_str(&s).expect("invalid literal")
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
