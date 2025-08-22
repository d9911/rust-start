// Уровень 1: Простые операции
// Базовые математические операции и преобразования типов

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 1: Простые операции");
    println!("{}", "=".repeat(40));
    
    arithmetic_operations();
    type_conversions();
    string_operations();
    println!();
}

// Функция 1: Арифметические операции
fn arithmetic_operations() {
    println!("\n🔹 Функция 1: Арифметические операции");
    
    let a: i32 = 10;
    let b: i32 = 3;
    
    println!("a = {}, b = {}", a, b);
    println!("Сложение: {} + {} = {}", a, b, a + b);
    println!("Вычитание: {} - {} = {}", a, b, a - b);
    println!("Умножение: {} * {} = {}", a, b, a * b);
    println!("Деление: {} / {} = {}", a, b, a / b);
    println!("Остаток: {} % {} = {}", a, b, a % b);
    
    // Возведение в степень
    let power = a.pow(2);
    println!("Возведение в степень: {}^{} = {}", a, 2, power);
    
    // Корень
    let sqrt = (a as f64).sqrt();
    println!("Квадратный корень из {} = {:.2}", a, sqrt);
}

// Функция 2: Преобразования типов
fn type_conversions() {
    println!("\n🔹 Функция 2: Преобразования типов");
    
    // Явное преобразование (casting)
    let int_num = 42;
    let float_num = int_num as f64;
    println!("Целое {} -> float {}", int_num, float_num);
    
    // Преобразование с потерей данных
    let big_num = 1000;
    let small_num = big_num as u8;
    println!("Большое число {} -> маленькое {}", big_num, small_num);
    
    // Преобразование символа в число
    let char_a = 'A';
    let char_code = char_a as u8;
    println!("Символ '{}' -> код {}", char_a, char_code);
    
    // Преобразование числа в символ
    let code = 65;
    let char_from_code = char::from_u32(code).unwrap();
    println!("Код {} -> символ '{}'", code, char_from_code);
}

// Функция 3: Операции со строками
fn string_operations() {
    println!("\n🔹 Функция 3: Операции со строками");
    
    let text = "Hello, Rust!";
    
    // Длина строки
    println!("Длина строки '{}': {}", text, text.len());
    
    // Проверка на пустоту
    println!("Строка пустая: {}", text.is_empty());
    
    // Содержит подстроку
    println!("Содержит 'Rust': {}", text.contains("Rust"));
    
    // Замена
    let replaced = text.replace("Rust", "World");
    println!("После замены: {}", replaced);
    
    // Разделение на части
    let parts: Vec<&str> = text.split(", ").collect();
    println!("Части после разделения: {:?}", parts);
    
    // Приведение к верхнему/нижнему регистру
    println!("Верхний регистр: {}", text.to_uppercase());
    println!("Нижний регистр: {}", text.to_lowercase());
    
    // Объединение строк
    let part1 = "Hello";
    let part2 = "World";
    let combined = format!("{} {}", part1, part2);
    println!("Объединенная строка: {}", combined);
}
