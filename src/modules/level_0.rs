// Уровень 0: Базовые типы данных
// Самый простой уровень - знакомство с основными типами

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 0: Базовые типы данных");
    println!("{}", "=".repeat(40));
    
    basic_types();
    variables_demo();
    constants_demo();
    println!();
}

// Функция 1: Базовые типы данных
fn basic_types() {
    println!("\n🔹 Функция 1: Базовые типы данных");
    
    // Целые числа
    let small_int: i32 = 42;
    let unsigned_int: u32 = 100;
    
    // Числа с плавающей точкой
    let float_num: f64 = 3.14159;
    
    // Логический тип
    let is_true: bool = true;
    
    // Символ
    let emoji: char = '🚀';
    
    // Строки
    let text: &str = "Привет, Rust!";
    let owned_string: String = String::from("Владение в Rust");
    
    println!("Целое число: {}", small_int);
    println!("Беззнаковое целое: {}", unsigned_int);
    println!("Число с плавающей точкой: {:.2}", float_num);
    println!("Логическое значение: {}", is_true);
    println!("Символ: {}", emoji);
    println!("Строковый срез: {}", text);
    println!("Строка с владением: {}", owned_string);
}

// Функция 2: Работа с переменными
fn variables_demo() {
    println!("\n🔹 Функция 2: Работа с переменными");
    
    // Неизменяемая переменная
    let x = 10;
    println!("Неизменяемая переменная: {}", x);
    
    // Изменяемая переменная
    let mut y = 5;
    println!("До изменения: {}", y);
    y = 15;
    println!("После изменения: {}", y);
    
    // Теневая переменная (shadowing)
    let z = "текст";
    let z = z.len();
    println!("Теневая переменная (длина строки): {}", z);
}

// Функция 3: Константы
fn constants_demo() {
    println!("\n🔹 Функция 3: Константы");
    
    // Константа
    const MAX_POINTS: u32 = 100_000;
    const PI: f64 = 3.14159265359;
    
    // Статическая переменная
    static APP_NAME: &str = "Rust Learning App";
    
    println!("Максимальные очки: {}", MAX_POINTS);
    println!("Число Пи: {:.4}", PI);
    println!("Название приложения: {}", APP_NAME);
}
