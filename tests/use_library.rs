//! A series of tests to ensure the generated crate has the API we expect

#[test]
#[should_panic]
fn make_peripherals_twice() {
    arm_example_pac::_test_reset();
    let _p = arm_example_pac::Peripherals::new();
    let _p = arm_example_pac::Peripherals::new();
}

#[test]
fn make_peripherals() {
    arm_example_pac::_test_reset();
    let _p = arm_example_pac::Peripherals::new();
}

#[test]
fn make_handle() {
    let timer0: arm_example_pac::timer0::MmioTimer0Regs = unsafe { arm_example_pac::timer0::Timer0::new_mmio_handle() };
    let _ptr: *mut u32 = timer0.pointer_to_dummy();
}
