fn sort(arr : &mut [i32]){
    let len = arr.len();
    for _ in 0..2 {
        for i in 0..len {
            for j in 0..i {
                let a = &arr[i];
                let b = &arr[j];
                if a<b {
                    (arr[i],arr[j]) = (arr[j],arr[i]);
                }
            }
        }
    }
}

fn word(s : &str){
    let mut s1 = s.to_string();
    let s2 = s1.remove(0);
    if let Some(_) = "aiueoy".find(s2) {
        println!("{s}-hay");
    } else {
        println!("{s1}-{s2}ay");
    }
}

fn main() {
    
    let mut a = Vec::<i32>::new();
    a = vec![1,2,3,4,5,2,4,5,2,1,4];
    let to_str = |arr:&[i32]| {
        let mut s = String::new();
        for i in arr {
            s+=&i.to_string();
        }
        s
    };
    println!("{}",to_str(&a));
    sort(&mut a);
    println!("{}",to_str(&a));
    drop(a);
    let ph = String::from("hello world");
    let words = ph.split(" ");
    let _= words.map(word).collect::<Vec<_>>();
    
}