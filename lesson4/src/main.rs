use lesson4::vectors;
use lesson4::pig_latin;

//push
//get
//&v[0]
//for i in &mut v
//*i += 50

fn main() {
    //Ex 1
    let list = vec![1,4,3,5,
                    7,4,7,9,
                    3,4,6,8,
                    2,4,7,5,
                    3,4,7,3,
                    7,7,7,7];
    
    println!("{}",vectors::avr(&list));
    
    let mut list_copy = vectors::copy(&list);

    
    println!("{:?}",list);

    vectors::sort(&mut list_copy);
    println!("{:?}",list_copy);
    println!("{}",vectors::median(&list));
    println!("{}",vectors::moda(&list));
    
    //Ex2
    println!("{}",pig_latin::translate("first apple"));

    
}
