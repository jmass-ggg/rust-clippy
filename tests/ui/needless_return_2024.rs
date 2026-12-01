//@ edition: 2024
// run-rustfix
#![warn(clippy::needless_return)]

use std::cell::RefCell;

fn borrowed_temporary() -> String {
    let value = RefCell::new(String::from("value"));
    return value.borrow().clone();
    //~^ needless_return
}

fn ordinary_return() -> u32 {
    return 42;
    //~^ needless_return
}

fn main() {
    assert_eq!(borrowed_temporary(), "value");
    assert_eq!(ordinary_return(), 42);
}

struct Droppable<'a>(&'a str);
impl Drop for Droppable<'_> {
    fn drop(&mut self) {
        println!("{}", self.0);
    }
}
impl Droppable<'_> {
    fn value(&self) -> usize {
        1
    }
}

fn nested() -> usize {
    let _outer = Droppable("outer");
    {
        let _inner = Droppable("inner");
        return Droppable("temporary").value();
        //~^ needless_return
    }
}
fn branches(flag: bool) -> usize {
    let c = RefCell::new(String::from("value"));
    if flag {
        return c.borrow().len();
        //~^ needless_return
    } else {
        return c.borrow().len() + 1;
        //~^ needless_return
    }
}
fn arms(flag: bool) -> usize {
    let c = RefCell::new(String::from("value"));
    match flag {
        true => return c.borrow().len(),
        //~^ needless_return
        false => return c.borrow().len(),
        //~^ needless_return
    }
}
fn closure() -> usize {
    let f = || {
        let c = RefCell::new(String::from("value"));
        return c.borrow().len();
        //~^ needless_return
    };
    f()
}
fn multiple() -> usize {
    let _local = Droppable("local");
    return Droppable("first").value() + Droppable("second").value();
    //~^ needless_return
}
macro_rules! generated {
    () => {{
        return 1;
    }};
}
fn macro_return() -> usize {
    generated!()
}
