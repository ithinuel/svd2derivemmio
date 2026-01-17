/*!
Auto-generated Peripheral Access Crate for the ARM Ltd. ARM_Example

## Licence

```text
ARM Limited (ARM) is supplying this software for use with Cortex-M
processor based microcontroller, but can be equally used for other
suitable  processor architectures. This file can be freely distributed.
Modifications to this file shall be clearly marked.

THIS SOFTWARE IS PROVIDED "AS IS".  NO WARRANTIES, WHETHER EXPRESS, IMPLIED
OR STATUTORY, INCLUDING, BUT NOT LIMITED TO, IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE APPLY TO THIS SOFTWARE.
ARM SHALL NOT, IN ANY CIRCUMSTANCES, BE LIABLE FOR SPECIAL, INCIDENTAL, OR
CONSEQUENTIAL DAMAGES, FOR ANY REASON WHATSOEVER.
```
*/
/// Contains one owned object for each peripheral in the system
pub struct Peripherals {
    pub timer0: timer0::Timer0,
    pub timer1: timer1::Timer1,
    pub timer2: timer2::Timer2,
}
static TAKEN: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(
    false,
);
#[doc(hidden)]
pub fn _test_reset() {
    TAKEN.store(false, core::sync::atomic::Ordering::Relaxed);
}
impl Peripherals {
    /// Create the structure
    ///
    /// **Note:** Only call this function once. It will panic if you call it a second time.
    pub fn new() -> Peripherals {
        if !TAKEN.load(core::sync::atomic::Ordering::Relaxed) {
            TAKEN.store(true, core::sync::atomic::Ordering::Relaxed);
            Peripherals {
                timer0: unsafe { timer0::Timer0::new() },
                timer1: unsafe { timer1::Timer1::new() },
                timer2: unsafe { timer2::Timer2::new() },
            }
        } else {
            panic!("Peripherals taken twice")
        }
    }
}
///Code to handle the TIMER0 peripheral
pub mod timer0 {
    ///Defines the registers of the TIMER0 peripheral
    #[derive(derive_mmio::Mmio)]
    #[mmio(no_ctors)]
    #[repr(C)]
    pub struct Timer0Regs {
        #[mmio(PureRead, Write, Modify)]
        pub dummy: u32,
    }
    ///Represents ownership of the TIMER0 peripheral
    ///
    ///You must call [`borrow()`](Self::borrow) to access its registers.
    pub struct Timer0 {
        _hidden: (),
    }
    impl Timer0 {
        /// The base address of this peripheral
        pub const PTR: *mut u32 = 0x40010000 as *mut u32;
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
        /// Create a new temporary handle to this peripheral.
        ///
        /// Does not represent ownership of the peripheral but allows full
        /// access to its registers.
        ///
        /// # Safety
        ///
        /// Do not create multiple handles unless you have taken precautions to
        /// ensure you do not perform read/write/modify races on any of its
        /// registers.
        pub unsafe fn new_mmio_handle() -> MmioTimer0Regs<'static> {
            MmioTimer0Regs {
                ptr: Self::PTR as _,
                phantom: core::marker::PhantomData,
            }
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
        pub fn borrow(&mut self) -> MmioTimer0Regs<'_> {
            MmioTimer0Regs {
                ptr: Self::PTR as _,
                phantom: core::marker::PhantomData,
            }
        }
    }
}
///Code to handle the TIMER1 peripheral
pub mod timer1 {
    ///Defines the registers of the TIMER1 peripheral
    #[derive(derive_mmio::Mmio)]
    #[mmio(no_ctors)]
    #[repr(C)]
    pub struct Timer1Regs {
        #[mmio(PureRead, Write, Modify)]
        pub dummy: u32,
    }
    ///Represents ownership of the TIMER1 peripheral
    ///
    ///You must call [`borrow()`](Self::borrow) to access its registers.
    pub struct Timer1 {
        _hidden: (),
    }
    impl Timer1 {
        /// The base address of this peripheral
        pub const PTR: *mut u32 = 0x40010100 as *mut u32;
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
        /// Create a new temporary handle to this peripheral.
        ///
        /// Does not represent ownership of the peripheral but allows full
        /// access to its registers.
        ///
        /// # Safety
        ///
        /// Do not create multiple handles unless you have taken precautions to
        /// ensure you do not perform read/write/modify races on any of its
        /// registers.
        pub unsafe fn new_mmio_handle() -> MmioTimer1Regs<'static> {
            MmioTimer1Regs {
                ptr: Self::PTR as _,
                phantom: core::marker::PhantomData,
            }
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
        pub fn borrow(&mut self) -> MmioTimer1Regs<'_> {
            MmioTimer1Regs {
                ptr: Self::PTR as _,
                phantom: core::marker::PhantomData,
            }
        }
    }
}
///Code to handle the TIMER2 peripheral
pub mod timer2 {
    ///Defines the registers of the TIMER2 peripheral
    #[derive(derive_mmio::Mmio)]
    #[mmio(no_ctors)]
    #[repr(C)]
    pub struct Timer2Regs {
        #[mmio(PureRead, Write, Modify)]
        pub dummy: u32,
    }
    ///Represents ownership of the TIMER2 peripheral
    ///
    ///You must call [`borrow()`](Self::borrow) to access its registers.
    pub struct Timer2 {
        _hidden: (),
    }
    impl Timer2 {
        /// The base address of this peripheral
        pub const PTR: *mut u32 = 0x40010200 as *mut u32;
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
        /// Create a new temporary handle to this peripheral.
        ///
        /// Does not represent ownership of the peripheral but allows full
        /// access to its registers.
        ///
        /// # Safety
        ///
        /// Do not create multiple handles unless you have taken precautions to
        /// ensure you do not perform read/write/modify races on any of its
        /// registers.
        pub unsafe fn new_mmio_handle() -> MmioTimer2Regs<'static> {
            MmioTimer2Regs {
                ptr: Self::PTR as _,
                phantom: core::marker::PhantomData,
            }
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
        pub fn borrow(&mut self) -> MmioTimer2Regs<'_> {
            MmioTimer2Regs {
                ptr: Self::PTR as _,
                phantom: core::marker::PhantomData,
            }
        }
    }
}
