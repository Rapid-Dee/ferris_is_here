use std::io;
use anyhow::Context;
//РАСТИШКИ
//Rustaceans

//===========
//|CONSTANTS|
//===========

const LOGO : [&str; 8] = [
    "┌──────────────────────╖",
    "│   █                  ║",
    "│███████               ║",
    "│   █                  ║",
    "│███████               ║",
    "│█     █               ║",
    "│█     █ HELLO, RUST!!!║",
    "╘══════════════════════╝",
];

const INFO : [&str; 3] = [
    "┌─────────────────────────────────────────────────────────╖",
    "│This is program will demonstrate a basic Rust functional.║",
    "╘═════════════════════════════════════════════════════════╝",
];

//===========
//|FUNCTIONS|
//===========

// flush array slice in terminal
fn flush_array(a:&[&str]){
    for i in a {
        println!("{}",i);
    }
}

//get user input, convert into i32 and return bac
/*
fn get_i32() -> i32 {
    let mut a = String::new();
    io::stdin().read_line(&mut a).expect("");
    a.trim().parse().unwrap();

}
*/
fn get_i32() -> anyhow::Result<i32> {
    let mut a = String::new();
    io::stdin().read_line(&mut a).context("Не удалось считать ввод!")?;
    a.trim().parse().context("Введено не число!")
}

//====================
//|MAIN FUNCTION HERE|
//====================

fn main(){
    //introduction text
    flush_array(&LOGO);
    flush_array(&INFO);
    println!("type even or odd number:");

    //get user's input
    //let n = get_i32();
    let n = match get_i32() {
        Err(err) => {
            let final_error = err.context("Не удалось получить число!");
            let error_chain = final_error.chain();
            for error in error_chain {
                println!("{error}");
            }
            return;
        },
        Ok(n) => n,
    };

    //test, which is number
    match n {
        n if n%2==0 => println!("EVEN NUMBER"),
        _ => println!("ODD NUMBER"),
    }
}