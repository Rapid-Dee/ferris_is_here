pub mod generic {
    pub fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
        let mut largest = &list[0];

        for item in list {
            if item > largest {
                largest = item;
            }
        }

        largest
    }
    #[derive(Debug)]
    pub struct Point<T, U> {
        pub x: T,
        pub y: U,
    }
}
pub mod tipaz {
    pub trait Summary {
        fn summarize(&self) -> String;
    }
    pub struct TextPage {
        pub headline: String,
        pub text: String,
    }
    impl Summary for TextPage {
        fn summarize(&self) -> String {
            format!("{}: {}",self.headline, self.text)
        }
    }
    pub struct NewsArticle {
        pub headline: String,
        pub text: String,
        pub author: String,
    }
    impl Summary for NewsArticle {
        fn summarize(&self) -> String {
            format!("\t_-{}-_\n{}\n\t\t-{}",self.headline, self.text,self.author)
        }
    }
    //<T: Summary>(item: &T)
    pub fn notify(item: &impl Summary) {
        println!("{}",item.summarize());
    }

}