use crate::dice::Dice;
use std::io::stdin;

const ASCII_DICE: [[&str; 5]; 6] = [
    [
        "┌─────┬─┐",
        "│     │ │",
        "│  ●  │ │",
        "│     │ │",
        "└─────┴─┘",
    ],
    [
        "┌─────┬─┐",
        "│●    │ │",
        "│     │ │",
        "│    ●│ │",
        "└─────┴─┘",
    ],
    [
        "┌─────┬─┐",
        "│●    │ │",
        "│  ●  │ │",
        "│    ●│ │",
        "└─────┴─┘",
    ],
    [
        "┌─────┬─┐",
        "│●   ●│ │",
        "│     │ │",
        "│●   ●│ │",
        "└─────┴─┘",
    ],
    [
        "┌─────┬─┐",
        "│●   ●│ │",
        "│  ●  │ │",
        "│●   ●│ │",
        "└─────┴─┘",
    ],
    [
        "┌─────┬─┐",
        "│● ● ●│ │",
        "│     │ │",
        "│● ● ●│ │",
        "└─────┴─┘",
    ],
];

pub fn run() {
    let mut rng = rand::rng();
    let mut incorrect_input_flag = false;
    let mut current_dices: Option<(Dice, Dice)> = None;

    loop {
        clearscreen::clear().expect("Не удалось очистить консоль");
        println!("d для броска кубиков");
        println!("q для выхода");
        if incorrect_input_flag {
            println!("Некорректный ввод, требуется d или q");
            incorrect_input_flag = false;
        }
        if let Some((d1, d2)) = &current_dices {
            // Короче на этом моменте, в самом конце, я вспомнил что у тебя они печатались горизонтально
            // Я сделал get_ascii_art() в виде String, т.к. вдруг я захочу как-то отдельно печатать кубик,
            // или печатать его где-то в интерфейсе

            // И тут был был большой момент о том, что я проебался и мне придётся разбирать строку String на линии,
            // и дескать я в попытке показать,
            // что нужно делать абстракции немного ошибся забыв о том, как должно быть
            // Но затем, благодаря абстракции над Dice, я смог легко заменить String на Vec<String> с линиями
            // Т.е. абстракции сначала мне запороли немного из-за моего затупа, но затем благодаря им я легко заменил код,
            // т.к. поведение отдельных маленьких функций легче поменять,
            // чем одной большой, сочитающей в себе их функции, к примеру как по сути делала твоя функция печати кубиков

            let d1_ascii_art = d1.get_ascii_art();
            let d2_ascii_art = d2.get_ascii_art();

            for (d1_ascii_art_line, d2_ascii_art_line) in d1_ascii_art.iter().zip(d2_ascii_art) {
                println!("{d1_ascii_art_line} {d2_ascii_art_line}");
            }
        }

        // По хорошему бы добавить обработку ошибок, но ты это и так примерно знаешь как делать, лень повторять код
        let mut input = String::new();
        stdin()
            .read_line(&mut input)
            .expect("Не удалось получить ввод");

        // Мы снова заодно сделали input немутабельным, что-бы случайно его не изменить
        // А так-же to_lowercase позволит реагировать на D и Q
        let input = input.trim().to_lowercase();

        match input.as_str() {
            "d" => {
                let d1 = Dice::new_random(&mut rng);
                let d2 = Dice::new_random(&mut rng);
                current_dices = Some((d1, d2));
            }
            "q" => {
                return;
            }
            _ => {
                incorrect_input_flag = true;
            }
        }
    }
}

// Вообще этот модуль не обязателен в данном случае, можно было бы и без него
// Но раз тема модули, то пусть будет
mod dice {
    // Делаем как указано в примере библиотеки rand
    use crate::ASCII_DICE;
    use rand::prelude::*;

    pub struct Dice {
        // Тут мог бы быть &str, но это требует знания о временах жизни ссылок
        ascii_art: Vec<String>,
    }
    impl Dice {
        // Создаёт случайный кубик
        pub fn new_random(rnd: &mut ThreadRng) -> Self {
            // Генерируем значение кубика
            let value = rnd.random_range(1..6);

            // Индекс может быть только типа usize, так что конвертируем значение в индекс и usize
            let index = (value - 1) as usize;
            let ascii_art_lines = ASCII_DICE[index];
            let mut ascii_art: Vec<String> = Vec::new();
            for line in ascii_art_lines {
                ascii_art.push(String::from(line));
            }

            // Кстати, если имя переменной соответсвует имени поля, то можно сделать так
            // Не требуется писать value: value и ascii_art: ascii_art
            Self { ascii_art }
        }

        // Возвращает ASCII арт, соотвествующий кубику
        // Мы бы могли возвращать &str, и не клонировать лишний раз строки,
        // но это требует знакомства с "временами жизни" ссылок
        pub fn get_ascii_art(&self) -> Vec<String> {
            self.ascii_art.clone()
        }
    }
}
