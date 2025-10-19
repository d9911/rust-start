// Модуль для функций разной сложности
// Уровни от 0 (самый простой) до 8 (самый сложный)

pub mod codewars_1_kyu;
pub mod codewars_7_kyu;
pub mod codewars_8;
pub mod estudiante_fn;
pub mod level_0; // Базовые типы данных
pub mod level_1; // Простые операции
pub mod level_2; // Условные конструкции
pub mod level_3; // Циклы и итерации
pub mod level_4; // Функции и модули
pub mod level_5; // Структуры и перечисления
pub mod level_6; // Обработка ошибок
pub mod level_7; // Продвинутые концепции
pub mod level_8;
// Экспертный уровень

// Функция для запуска всех примеров
#[allow(dead_code)]
pub fn run_all_examples() {
    println!("🚀 Запуск всех примеров по уровням сложности\n");
    level_0::run_examples();
    level_1::run_examples();
    level_2::run_examples();
    level_3::run_examples();
    level_4::run_examples();
    codewars_8::run_examples();
    codewars_7_kyu::run_examples();
    level_5::run_examples();
    level_6::run_examples();
    level_7::run_examples();
    level_8::run_examples();
    codewars_1_kyu::run_examples();
}

// Функция для запуска конкретного уровня
#[allow(dead_code)]
pub fn run_level(level: u8) {
    match level {
        0 => level_0::run_examples(),
        1 => level_1::run_examples(),
        2 => level_2::run_examples(),
        3 => level_3::run_examples(),
        4 => {
            level_4::run_examples();
            codewars_8::run_examples();
        }
        5 => {
            level_5::run_examples();
            codewars_7_kyu::run_examples();
        }
        6 => level_6::run_examples(),
        7 => level_7::run_examples(),
        8 => level_8::run_examples(),
        11 => codewars_1_kyu::run_examples(),
        99 => estudiante_fn::run_examples(),
        _ => println!("❌ Уровень {} не существует. Доступны уровни 0-8", level),
    }
}
