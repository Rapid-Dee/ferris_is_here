use lesson5::generic;
use lesson5::tipaz::{notify, TextPage, NewsArticle};
fn main() {
    let list:Vec<i32> = vec![1,5,4];
    println!("{}",generic::largest(&list));
    
    let dot = generic::Point { x:0i32, y:0.0f32 };
    println!("{:?}",dot);

    let page = TextPage {
        headline: String::from("Hi"),
        text: String::from("don't waste your time."),
    };
    let article = NewsArticle {
        headline: String::from("Hi"),
        text: String::from("don't waste your time."),
        author: String::from("D."),
    };
    notify(&article);
    notify(&page);
}
