#[derive(Debug)]
enum MyBox {
    Cons(i32,Box<MyBox>),
    Nil,
}

use crate::MyBox::{Cons,Nil};
fn main() {
    let m : Box<[i32;10]> = Box::new([1,1,1,1,1,1,1,1,1,1]);
    println!("{}",m[0]);

}
/*enum List {
    Cons(i32, Rc<List>),
    Nil,
}

use crate::List::{Cons, Nil};
use std::rc::Rc;

fn main() {
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    let b = Cons(3, Rc::clone(&a));
    let c = Cons(4, Rc::clone(&a));
    print_list(&c);
}

fn print_list(list: &List) {
    let mut next: &List = list;
    loop {
        match next {
            Cons(v, rc) => {
                print!("{v} ");
                // &* берёт ссылку на List, * разыменовывает, получая List, а & берёт ссылку
                next = &*rc;
            }
            Nil => break,
        }
    }
}*/