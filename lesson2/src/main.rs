use std::io;

//structs
struct User {
    active: bool,
    username: String,
    login_count: i64,
}
impl User {
    fn init(username:String) -> User{
        let mut u = User {
            active: false,
            username,
            login_count: 0,
        };
        println!("new User is created - {}!",u.username);
        u.login();
        u
    }
    fn login(&mut self) {
        if !self.active {
            self.login_count+=1;
            self.active = true;
            println!("{} is online!",self.username);
        } else {
            println!("user already active!");
        }
    }
    fn logout(&mut self) {
        if self.active {
            self.active = false;
            println!("{} is offline!",self.username);
        } else {
            println!("user already inactive!");
        }
    }
    fn say(&self, s:String) {
        if self.active {
            println!("[{}]:\"{s}\"",self.username);
        } else {
            println!("user can't speak - he is inactive!");
        }
    }
}
//enums
#[derive(Debug)]
enum Ip {
    V4(u8,u8,u8,u8),
    V6(String),
}
fn route(ip:Ip) {
    //println!("{:#?}",ip);
    match ip {
    Ip::V4(a,b,c,d) => println!("{a}.{b}.{c}.{d}"),
    Ip::V6(a) => println!("{a}"),
        
    }
    
}

fn main() {


    //structs
    let mut user = User::init(String::from("Macleod"));
    user.say(String::from("Hello, World!"));
    user.logout();
    



    //для читабельности :3
    println!("====================");
    

    

    //enums
    let four = Ip::V4(127,0,0,1);
    let six = Ip::V6(String::from("::1"));
    
    route(four);
    route(six);
    


    //для читабельности :3
    println!("====================");




    //Option wit enums
    
    //get input
    println!("some(1) or None(0)? - ");
    
    //ПРАКТИКА - ИСПОЛЬЗОВАНИЕ match!!!
    
    //выбор
    let mut awnser:i32 = -1;

    //цикл для выбора
    while awnser==-1 {

        //строка для ввода
        let mut input = String::new();
        let _ = io::stdin().read_line(&mut input);

        //обработка строки и перевод её в целочисленное значение
        awnser = match input.trim().parse() {
            Ok(n) if { n >=0 && n<=1 } => { n },
            Err(n) => { println!("{n}"); -1 },
            _ => {println!("not correct input"); -1},
        };
    }
    
    println!("your choice is - {awnser}");
    //end of get input :3
    

    // match enum Option<T>
    let var:Option<i32>;
    if awnser == 0 {
        var = None;
    } else { var = Some(64); }
    
    match var {
        Some(a) => println!("{a}"),
        None => println!("сорри я такое не печатаю..."),
    }
    
}