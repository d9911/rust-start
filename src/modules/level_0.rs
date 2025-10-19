// Уровень 0: Базовые типы данных
// Самый простой уровень - знакомство с основными типами

use crate::{APP_NAME, MAX_POINTS};

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 0: Базовые типы данных");
    println!("{}", "=".repeat(40));
    //
    println!("🚀 Rust Learning - Модульная система по уровням сложности");
    println!("{}", "=".repeat(60));
    println!("Доступные команды:");
    println!("1. Запустить все уровни: modules::run_all_examples()");
    println!("2. Запустить конкретный уровень: modules::run_level(0-8)");
    println!("3. Или измените код в main() для запуска нужного уровня");
    println!("{}", "=".repeat(60));

    // Используем константы и статические переменные
    println!("📊 Информация о проекте:");
    println!("   Максимальные очки: {}", MAX_POINTS);
    println!("   Название приложения: {}", APP_NAME);

    //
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
    let z = z.len(); //"текст" в UTF-8 занимает 10 байт (потому что каждый русский символ = 2 байта).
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
