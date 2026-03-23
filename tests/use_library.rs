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
    use arm_example_pac::timer0::MmioTimer0Trait;
    let mut timer0 = unsafe { arm_example_pac::timer0::Timer0::new() };
    let timer0: arm_example_pac::timer0::MmioTimer0Regs = timer0.as_mmio();
    let _ptr: *mut u32 = timer0.pointer_to_dummy();
}

#[test]
fn borrow_peripheral() {
    use arm_example_pac::timer0::MmioTimer0Trait;
    arm_example_pac::_test_reset();
    let p = arm_example_pac::Peripherals::new();
    let mut timer0: arm_example_pac::timer0::Timer0 = p.timer0;
    let mmio_handle: arm_example_pac::timer0::MmioTimer0Regs = timer0.as_mmio();
    // This line should be a compile error - you'll have to manually check it though
    // let _error: arm_example_pac::timer0::MmioTimer0Regs = timer0.as_mmio();
    let _ptr = mmio_handle.pointer_to_dummy();
}
