// This file contains the Stack struct and its implementation. 
// The Stack struct is used to manage the stack of numbers in the calculator. 
// It provides methods to push and pop numbers from the stack, as well as to 
// get the current state of the stack. 
// 
// The Stack struct is purely functional. It has nothing to do with how the stack is
// displayed.
// The STACK itself is a static variable that is protected by a Mutex. 
// This allows for safe concurrent access to the stack from multiple threads.

use crate::display::DisplayStyle;
// #[derive(Copy, Clone)]
use spin::Mutex;

#[derive(Copy, Clone)]
pub struct Stack(f64, f64, f64, f64, bool, usize);
// pub struct Last_x(f64);

pub static DISPLAY_STYLE: Mutex<DisplayStyle> = Mutex::new(DisplayStyle::E(4));

pub static STACK: Mutex< Stack> = Mutex::new(Stack(0.0, 0.0, 0.0, 0.0, false, 0));

pub static LAST_X: Mutex <f64> = Mutex::new(0.0);

// const NUMBERS_A: &'static [f64] = &[
//     123456789.0,
//     12345678.9,
//     1234567.89,
//     123456.789,
//     12345.6789,
//     1234.56789,
//     123.456789,
//     12.3456789,
//     1.23456789,
//     0.123456789,
//     0.0123456789,
//     0.00123456789,
//     0.000123456789,
//     0.0000123456789,
//     0.00000123456789,
//     0.000000123456789,
//     0.0000000123456789,
//     0.00000000123456789,
//     0.0,
// ];

// const NUMBERS_B: &'static [f64] = &[
//     10000000000.1,
//     1000000000.1,
//     10000000.001,
//     1000000.0001,
//     100000.00001,
//     10000.0000,
//     1000.0001,
//     100.000001,
//     10.0000001,
//     1.00000001,
//     0.100000001,
//     0.0100000001,
//     0.00100000001,
//     0.000100000001,
//     0.0000100000001,
//     0.00000100000001,
//     0.000000100000001,
//     0.000000010000010,
//     0.0,
// ];

pub fn set_lastx(lx: f64) {
    let mut value = LAST_X.lock();
    *value = lx;
}


impl Stack {

     // Rolls the whole stack down and moves x into t position
     pub fn roll_down(){
        let mut stack = STACK.lock();//.fetch_all();

        let w: f64 = stack.0;
        stack.0 = stack.1;
        stack.1 = stack.2;
        stack.2 = stack.3;
        stack.3 = w;
     }

    pub fn push_x() {
        let mut stack = STACK.lock();//.fetch_all();

        stack.3 = stack.2;
        stack.2 = stack.1;
        stack.1 = stack.0;
        // stack.0 = x;
        stack.4 = true;


        // Leaves x in y and in x
    }

    pub fn set_x(x: f64){
        let mut stack = STACK.lock();
        stack.0 = x;
    }

    pub fn get_x()->f64{
        let stack = STACK.lock();
        stack.0 
    }

    pub fn get_all() -> (f64, f64, f64, f64, bool, usize){
        let stack = STACK.lock();
        (stack.0, stack.1, stack.2, stack.3, stack.4, stack.5)
    }

    pub fn set_all(x: f64, y: f64, z: f64, t: f64, changed: bool, index: usize){
        let mut stack = STACK.lock();
        stack.0 = x;
        stack.1 = y;
        stack.2 = z;
        stack.3 = t;
        stack.4 = changed;
        stack.5 = index;
    }

    pub fn swapxy(){
        let mut stack = Stack::get_all();
        let temp = stack.0;
        stack.0 = stack.1;
        stack.1 = temp;
        Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);
    }

}