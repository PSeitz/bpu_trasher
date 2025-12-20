use std::arch::asm;
use std::hint::black_box;
/// This function should not be inlined by the compiler to prevent the generated code from being optimized out
#[inline(never)]
pub fn do_something(val: u32) {
    black_box(val);
}
#[inline(never)]
pub fn eval_branches_0(random: &mut dyn FnMut() -> u32) {
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
}
#[inline(never)]
pub fn eval_branches_1(random: &mut dyn FnMut() -> u32) {
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
}
#[inline(never)]
pub fn eval_branches_2(random: &mut dyn FnMut() -> u32) {
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
}
#[inline(never)]
pub fn eval_branches_3(random: &mut dyn FnMut() -> u32) {
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
}
#[inline(never)]
pub fn eval_branches_4(random: &mut dyn FnMut() -> u32) {
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
}
#[inline(never)]
pub fn eval_branches_5(random: &mut dyn FnMut() -> u32) {
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
}
#[inline(never)]
pub fn eval_branches_6(random: &mut dyn FnMut() -> u32) {
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
}
#[inline(never)]
pub fn eval_branches_7(random: &mut dyn FnMut() -> u32) {
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
    }
    let val = random();
    if val % 2 == 1 {
        do_something(val);
    }
    unsafe {
        asm!("nop");
        asm!("nop");
        asm!("nop");
    }
}
#[inline(never)]
pub fn eval_branches(random: &mut dyn FnMut() -> u32) {
    eval_branches_0(random);
    eval_branches_1(random);
    eval_branches_2(random);
    eval_branches_3(random);
    eval_branches_4(random);
    eval_branches_5(random);
    eval_branches_6(random);
    eval_branches_7(random);
}
