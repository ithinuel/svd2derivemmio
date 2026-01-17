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
        let mut licence_text = String::new();
        for line in self.device.license_text.as_deref().unwrap_or_default().lines() {
            log::debug!("LIC < {:?}", line);
            let mut line = line.trim();
            // remove literal slash-n text in the XML
            line = line.trim_end_matches("\\n");
            log::debug!("LIC > {:?}", line);
            licence_text.push_str(line);
            licence_text.push('\n');
        }
        let doc_comment = format!(
            "\nAuto-generated Peripheral Access Crate for the {}\n\n## Licence\n\n```text\n{}```\n",
            device_name, licence_text
        );
        let peripheral_struct = self.generate_lib_peripheral_struct()?;
        let modules = self.generate_lib_module_list_tokens()?;
        let contents = quote::quote! {
            #![doc = #doc_comment]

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
        if let Some(derived_from) = &self.inner.derived_from {
            self.module_tokens_derived_from(derived_from)
        } else {
            self.module_tokens_non_derived()
        }
    }

    /// Code-gen when this is derived from something else
    fn module_tokens_derived_from(&self, other_type: &str) -> Result<proc_macro2::TokenStream, Error> {
        let mod_name = self.lower_name();
        log::info!("Generating derived module for {}", mod_name);
        let mod_doc = format!("Code to handle the {} peripheral", self.name());
        let (other_module, other_mmio_struct, other_registers_struct) = self.other_mmio_struct_name(other_type);
        let ownership_struct = self.owned_struct_name();
        let ownership_struct_doc = format!("Represents ownership of the {} peripheral", self.name());
        let base_address = hex_literal(self.inner.base_address as u32);
        let contents = quote::quote! {
            #[doc=#mod_doc]
            pub mod #mod_name {
                #[doc=#ownership_struct_doc]
                #[doc=""]
                #[doc="You must call [`borrow()`](Self::borrow) to access its registers."]
                pub struct #ownership_struct { _hidden: () }

                impl #ownership_struct {
                    /// The base address of this peripheral
                    pub const PTR: *mut u32 = #base_address as *mut u32;

                    /// Create a new instance representing ownership of this peripheral
                    ///
                    /// # Safety
                    ///
                    /// Do not create multiple objects unless you have taken precautions to
                    /// ensure you do not perform read/write/modify races on any of its
                    /// registers.
                    pub(crate) unsafe fn new() -> Self {
                        Self { _hidden: () }
                    }

                    /// Create a new handle to this peripheral.
                    ///
                    /// Does not represent ownership of the peripheral but allows full
                    /// access to its registers.
                    ///
                    /// # Safety
                    ///
                    /// Do not create multiple handles unless you have taken precautions to
                    /// ensure you do not perform read/write/modify races on any of its
                    /// registers.
                    pub unsafe fn new_mmio_handle() -> super::#other_module::#other_mmio_struct<'static> {
                        // Safety: caller handles invariants
                        unsafe { super::#other_module::#other_registers_struct::new_mmio_at(Self::PTR as _) }
                    }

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
                    pub fn borrow(&mut self) -> super::#other_module::#other_mmio_struct<'_> {
                        // Safety: we own this peripheral, and the returned object mutably borrows self
                        unsafe { super::#other_module::#other_registers_struct::new_mmio_at(Self::PTR as _) }
                    }
                }
            }
        };
        Ok(contents)
    }

    /// Code-gen when this is not derived from something else
    fn module_tokens_non_derived(&self) -> Result<proc_macro2::TokenStream, Error> {
        let mod_name = self.lower_name();
        log::info!("Generating non-derived module for {}", mod_name);
        let mod_doc = format!("Code to handle the {} peripheral", self.name());
        let registers_struct = self.registers_struct_name();
        let registers_struct_doc = format!("Defines the registers of the {} peripheral", self.name());
        let mmio_struct = self.mmio_struct_name();
        let ownership_struct = self.owned_struct_name();
        let ownership_struct_doc = format!("Represents ownership of the {} peripheral", self.name());
        let base_address = hex_literal(self.inner.base_address as u32);
        let contents = quote::quote! {
            #[doc=#mod_doc]
            pub mod #mod_name {

                #[doc=#registers_struct_doc]
                #[derive(derive_mmio::Mmio)]
                #[repr(C)]
                pub struct #registers_struct {
                    #[mmio(PureRead, Write, Modify)]
                    pub dummy: u32,
                }

                #[doc=#ownership_struct_doc]
                #[doc=""]
                #[doc="You must call [`borrow()`](Self::borrow) to access its registers."]
                pub struct #ownership_struct { _hidden: () }

                impl #ownership_struct {
                    /// The base address of this peripheral
                    pub const PTR: *mut u32 = #base_address as *mut u32;

                    /// Create a new instance representing ownership of this peripheral
                    ///
                    /// # Safety
                    ///
                    /// Do not create multiple objects unless you have taken precautions to
                    /// ensure you do not perform read/write/modify races on any of its
                    /// registers.
                    pub(crate) unsafe fn new() -> Self {
                        Self { _hidden: () }
                    }

                    /// Create a new handle to this peripheral.
                    ///
                    /// Does not represent ownership of the peripheral but allows full
                    /// access to its registers.
                    ///
                    /// # Safety
                    ///
                    /// Do not create multiple handles unless you have taken precautions to
                    /// ensure you do not perform read/write/modify races on any of its
                    /// registers.
                    pub unsafe fn new_mmio_handle() -> #mmio_struct<'static> {
                        // Safety: caller handles invariants
                        unsafe { #registers_struct::new_mmio_at(Self::PTR as _) }
                    }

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
                    pub fn borrow(&mut self) -> #mmio_struct<'_> {
                        // Safety: we own this peripheral, and the returned object mutably borrows self
                        unsafe { #registers_struct::new_mmio_at(Self::PTR as _) }
                    }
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

    fn other_mmio_struct_name(
        &self,
        other_module: &str,
    ) -> (proc_macro2::Ident, proc_macro2::Ident, proc_macro2::Ident) {
        // this name is fixed by the derive_mmio macros to be the
        // `registers_struct_name()` name with "Mmio" on the front
        (
            Self::lower_name_with(other_module),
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
