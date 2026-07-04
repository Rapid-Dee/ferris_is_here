use std::io;

fn check_match(s:&str) -> i32 {
    let mut j = 0;
    for i in ["red","green","blue"] {
        if s == i {
            return j+1;
        }
        j+=1;
    }
    0
}

fn main() {
    let a = 123_456;
    println!("{a}");
    let mut d = String::new();
    io::stdin().read_line(&mut d).expect("fail");
    let gg = check_match("green");
    if gg>0 {
        println!("yaay!");
    }
    println!("{d}");
    let a = String::from("\x1b[3");
    for i in "0123456789".chars() {
        let h= String::from(i);
        let b = a.clone() + &h;
        println!("{b}mHello World!");
    }
}