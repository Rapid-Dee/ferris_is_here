use std::io;

//structs
struct User {
    active: bool,
    username: String,
    login_count: i64,
}
impl User {
    fn new(username: &str) -> User {
        let mut u = User {
            active: false,
            username: username.to_string(),
            login_count: 0,
        };
        println!("new User is created - {}!", u.username);
        u.login();
        u
    }
    fn login(&mut self) {
        if !self.active {
            self.login_count += 1;
            self.active = true;
            println!("{} is online!", self.username);
        } else {
            println!("user already active!");
        }
    }
    fn logout(&mut self) {
        if self.active {
            self.active = false;
            println!("{} is offline!", self.username);
        } else {
            println!("user already inactive!");
        }
    }
    // ИЗМЕНЕНИЕ 2
    fn say(&self, s: &str) {
        if self.active {
            println!("[{}]:\"{s}\"", self.username);
        } else {
            println!("user can't speak - he is inactive!");
        }
    }
}
//enums
#[derive(Debug)]
enum Ip {
    V4(u8, u8, u8, u8),
    V6(String),
}

// ИЗМЕНЕНИЕ 4
impl Ip {
    // ИЗМЕНЕНИЕ 5
    // Ранее тут было ip: Ip, опять же, вызов функции забирал владение и переменную нельзя было бы использовать далее
    fn route(&self) {
        //println!("{:#?}",ip);
        match self {
            Ip::V4(a, b, c, d) => println!("{a}.{b}.{c}.{d}"),
            Ip::V6(a) => println!("{a}"),
        }
    }
}

fn main() {
    //structs
    let mut user = User::new("Macleod");
    user.say("Hello, World!");
    user.logout();

    //для читабельности :3
    println!("====================");

    //enums
    let four = Ip::V4(127, 0, 0, 1);
    let six = Ip::V6(String::from("::1"));

    four.route();
    six.route();

    //для читабельности :3
    println!("====================");

    //Option wit enums

    //get input
    println!("some(1) or None(0)? - ");

    //ПРАКТИКА - ИСПОЛЬЗОВАНИЕ match!!!

    //выбор
    // Тут однозначно стоит использовать Option, вместо магического числа -1
    // ИЗМЕНЕНИЕ 6
    let mut answer: Option<i32> = None;

    //цикл для выбора
    while answer.is_none() {
        //строка для ввода
        let mut input = String::new();
        let _ = io::stdin().read_line(&mut input);

        //обработка строки и перевод её в целочисленное значение
        answer = match input.trim().parse() {
            // ИЗМЕНЕНИЕ 7 это условие более читаемое чем месиво из >= <=
            Ok(num) if num == 0 || num == 1 => Some(num),
            Err(err) => {
                println!("{err}");
                None
            }
            _ => {
                println!("not correct input");
                None
            }
        };
    }
    // Просто достаём значение, тут гарантированно не будет ошибки, ведь while закончился и тут гарантированно Some
    // Напоминаю, unwrap возвращает значение Some или падает если там None
    let answer = answer.unwrap();

    println!("your choice is - {answer}");
    //end of get input :3

    // match enum Option<T>
    let var: Option<i32>;
    if answer == 0 {
        var = None;
    } else {
        var = Some(64);
    }

    match var {
        Some(a) => println!("{a}"),
        None => println!("сорри я такое не печатаю...(введён 0)"),
    }
}
