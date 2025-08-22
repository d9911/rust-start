// Уровень 6: Обработка ошибок
// Result, Option, unwrap, expect, ? оператор, кастомные ошибки

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 6: Обработка ошибок");
    println!("{}", "=".repeat(40));
    
    option_examples();
    result_examples();
    custom_errors();
    println!();
}

// Функция 1: Option
fn option_examples() {
    println!("\n🔹 Функция 1: Option");
    
    // Создание Option
    let some_value = Some(42);
    let none_value: Option<i32> = None;
    
    println!("Some(42): {:?}", some_value);
    println!("None: {:?}", none_value);
    
    // Обработка Option с match
    match some_value {
        Some(value) => println!("Значение: {}", value),
        None => println!("Нет значения"),
    }
    
    match none_value {
        Some(value) => println!("Значение: {}", value),
        None => println!("Нет значения"),
    }
    
    // Методы Option
    let numbers = vec![1, 2, 3, 4, 5];
    
    // find возвращает Option
    let first_even = numbers.iter().find(|&&x| x % 2 == 0);
    match first_even {
        Some(&num) => println!("Первое четное число: {}", num),
        None => println!("Четных чисел нет"),
    }
    
    // unwrap (опасно!)
    let safe_value = Some("безопасно");
    println!("Безопасное значение: {:?}", safe_value);
    // let dangerous = none_value.unwrap(); // Это вызовет панику!
    
    // unwrap_or - безопасная альтернатива
    let value1 = some_value.unwrap_or(0);
    let value2 = none_value.unwrap_or(0);
    println!("unwrap_or: {} и {}", value1, value2);
    
    // map для преобразования
    let doubled = some_value.map(|x| x * 2);
    println!("Удвоенное значение: {:?}", doubled);
    
    // and_then для цепочки операций
    let result = some_value
        .filter(|&x| x > 40)
        .map(|x| x * 2);
    println!("Результат цепочки: {:?}", result);
    
    // if let для упрощения
    if let Some(value) = some_value {
        println!("if let нашел значение: {}", value);
    }
    
    // while let для циклов
    let mut numbers = vec![1, 2, 3, 4, 5];
    while let Some(num) = numbers.pop() {
        print!("{} ", num);
    }
    println!();
}

// Функция 2: Result
fn result_examples() {
    println!("\n🔹 Функция 2: Result");
    
    // Функции, возвращающие Result
    let success = divide(10.0, 2.0);
    let failure = divide(10.0, 0.0);
    
    println!("10 / 2 = {:?}", success);
    println!("10 / 0 = {:?}", failure);
    
    // Обработка Result с match
    match success {
        Ok(result) => println!("Результат: {}", result),
        Err(e) => println!("Ошибка: {}", e),
    }
    
    match failure {
        Ok(result) => println!("Результат: {}", result),
        Err(e) => println!("Ошибка: {}", e),
    }
    
    // Методы Result
    let file_content = read_file("example.txt");
    
    // unwrap_or_else - безопасная обработка
    let content = match file_content.as_ref() {
        Ok(content) => content,
        Err(_) => "Файл не найден",
    };
    println!("Содержимое файла: {}", content);
    
    // map для успешных результатов
    let length = file_content.as_ref().map(|content| content.len());
    println!("Длина файла: {:?}", length);
    
    // map_err для обработки ошибок
    let result = file_content.as_ref().map_err(|e| format!("Ошибка чтения: {}", e));
    println!("Результат с обработкой ошибки: {:?}", result);
    
    // and_then для цепочки операций
    let processed = file_content
        .and_then(|content| parse_content(content))
        .and_then(|data| validate_data(data));
    
    match processed {
        Ok(data) => println!("Данные успешно обработаны: {:?}", data),
        Err(e) => println!("Ошибка обработки: {}", e),
    }
    
    // ? оператор (в отдельной функции)
    let result = process_with_question_mark();
    println!("Результат с ? оператором: {:?}", result);
}

// Вспомогательные функции для Result
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Деление на ноль".to_string())
    } else {
        Ok(a / b)
    }
}

fn read_file(filename: &str) -> Result<String, String> {
    if filename == "example.txt" {
        Ok("Содержимое файла".to_string())
    } else {
        Err("Файл не найден".to_string())
    }
}

fn parse_content(content: String) -> Result<Vec<i32>, String> {
    // Имитация парсинга
    if content.contains("ошибка") {
        Err("Ошибка парсинга".to_string())
    } else {
        Ok(vec![1, 2, 3, 4, 5])
    }
}

fn validate_data(data: Vec<i32>) -> Result<Vec<i32>, String> {
    if data.is_empty() {
        Err("Данные пусты".to_string())
    } else {
        Ok(data)
    }
}

fn process_with_question_mark() -> Result<String, String> {
    let content = read_file("example.txt")?;
    let data = parse_content(content)?;
    let validated = validate_data(data)?;
    
    Ok(format!("Обработано {} элементов", validated.len()))
}

// Функция 3: Кастомные ошибки
fn custom_errors() {
    println!("\n🔹 Функция 3: Кастомные ошибки");
    
    // Использование кастомных ошибок
    let result1 = calculate_square_root(16.0);
    let result2 = calculate_square_root(-4.0);
    let result3 = calculate_square_root(0.0);
    
    println!("Корень из 16: {:?}", result1);
    println!("Корень из -4: {:?}", result2);
    println!("Корень из 0: {:?}", result3);
    
    // Обработка кастомных ошибок
    match result1 {
        Ok(value) => println!("Результат: {:.2}", value),
        Err(MathError::NegativeNumber) => println!("Ошибка: отрицательное число"),
        Err(MathError::ZeroNumber) => println!("Ошибка: ноль"),
    }
    
    // Использование в цепочке операций
    let calculations = vec![16.0, -4.0, 0.0, 25.0];
    
    for num in calculations {
        match calculate_square_root(num) {
            Ok(result) => println!("√{:.1} = {:.2}", num, result),
            Err(e) => println!("√{:.1} = Ошибка: {}", num, e),
        }
    }
    
    // Конвертация ошибок
    let result = perform_calculation("16");
    println!("Результат вычисления: {:?}", result);
}

// Кастомные ошибки
#[derive(Debug)]
enum MathError {
    NegativeNumber,
    ZeroNumber,
}

impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MathError::NegativeNumber => write!(f, "Нельзя извлечь корень из отрицательного числа"),
            MathError::ZeroNumber => write!(f, "Корень из нуля равен нулю"),
        }
    }
}

impl std::error::Error for MathError {}

fn calculate_square_root(x: f64) -> Result<f64, MathError> {
    if x < 0.0 {
        Err(MathError::NegativeNumber)
    } else if x == 0.0 {
        Err(MathError::ZeroNumber)
    } else {
        Ok(x.sqrt())
    }
}

// Более сложный пример с конвертацией ошибок
fn perform_calculation(input: &str) -> Result<f64, Box<dyn std::error::Error>> {
    let number: f64 = input.parse()?;
    let result = calculate_square_root(number)?;
    Ok(result)
}
