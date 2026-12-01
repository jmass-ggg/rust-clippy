//@ revisions: e2015 e2018 e2021
//@[e2015] edition: 2015
//@[e2018] edition: 2018
//@[e2021] edition: 2021
//@ check-pass
#![warn(clippy::needless_return)]

use std::cell::RefCell;

fn borrowed_temporary() -> String {
    let value = RefCell::new(String::from("value"));
    return value.borrow().clone();
}

fn main() {
    assert_eq!(borrowed_temporary(), "value");
}
