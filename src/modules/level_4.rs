// Уровень 4: Функции и модули
// Определение функций, параметры, возвращаемые значения, модули

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 4: Функции и модули");
    println!("{}", "=".repeat(40));
    
    basic_functions();
    function_parameters();
    closures();
    println!();
}

// Функция 1: Базовые функции
fn basic_functions() {
    println!("\n🔹 Функция 1: Базовые функции");
    
    // Вызов простой функции
    greet("Алиса");
    
    // Функция с возвращаемым значением
    let result = add(5, 3);
    println!("5 + 3 = {}", result);
    
    // Функция с несколькими возвращаемыми значениями
    let (sum, product) = calculate(4, 6);
    println!("Сумма: {}, Произведение: {}", sum, product);
    
    // Функция с условным возвратом
    let max_num = find_max(10, 20);
    println!("Максимум из 10 и 20: {}", max_num);
    
    // Рекурсивная функция
    let factorial = factorial(5);
    println!("Факториал 5: {}", factorial);
}

// Простая функция без параметров
fn greet(name: &str) {
    println!("Привет, {}!", name);
}

// Функция с параметрами и возвращаемым значением
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Функция с несколькими возвращаемыми значениями
fn calculate(a: i32, b: i32) -> (i32, i32) {
    (a + b, a * b)
}

// Функция с условным возвратом
fn find_max(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

// Рекурсивная функция
fn factorial(n: u32) -> u32 {
    if n <= 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}

// Функция 2: Параметры функций
fn function_parameters() {
    println!("\n🔹 Функция 2: Параметры функций");
    
    // Передача по значению
    let x = 10;
    let result = double_value(x);
    println!("Исходное значение: {}, Результат: {}", x, result);
    
    // Передача по ссылке
    let mut y = 20;
    println!("До изменения: {}", y);
    modify_value(&mut y);
    println!("После изменения: {}", y);
    
    // Передача слайса
    let numbers = vec![1, 2, 3, 4, 5];
    let sum = sum_slice(&numbers);
    println!("Сумма элементов {:?}: {}", numbers, sum);
    
    // Функция с переменным количеством параметров (через слайс)
    let result = sum_all(&[1, 2, 3, 4, 5]);
    println!("Сумма всех чисел: {}", result);
    
    // Функция с опциональными параметрами (через Option)
    let result1 = multiply_with_default(5, None);
    let result2 = multiply_with_default(5, Some(3));
    println!("5 * (по умолчанию 2) = {}", result1);
    println!("5 * 3 = {}", result2);
}

// Передача по значению
fn double_value(x: i32) -> i32 {
    x * 2
}

// Передача по изменяемой ссылке
fn modify_value(x: &mut i32) {
    *x *= 2;
}

// Передача слайса
fn sum_slice(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

// Функция с переменным количеством параметров
fn sum_all(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

// Функция с опциональными параметрами
fn multiply_with_default(a: i32, b: Option<i32>) -> i32 {
    a * b.unwrap_or(2)
}

// Функция 3: Замыкания (closures)
fn closures() {
    println!("\n🔹 Функция 3: Замыкания (closures)");
    
    // Простое замыкание
    let add_one = |x| x + 1;
    println!("5 + 1 = {}", add_one(5));
    
    // Замыкание с несколькими параметрами
    let multiply = |a, b| a * b;
    println!("4 * 6 = {}", multiply(4, 6));
    
    // Замыкание с захватом переменных из области видимости
    let factor = 10;
    let multiply_by_factor = |x| x * factor;
    println!("7 * {} = {}", factor, multiply_by_factor(7));
    
    // Замыкание с изменяемым состоянием
    let mut counter = 0;
    let mut increment = || {
        counter += 1;
        counter
    };
    
    println!("Счетчик: {}", increment());
    println!("Счетчик: {}", increment());
    println!("Счетчик: {}", increment());
    
    // Замыкание как параметр функции
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("Удвоенные числа: {:?}", doubled);
    
    // Замыкание с условной логикой
    let is_even = |x| x % 2 == 0;
    let even_numbers: Vec<i32> = numbers.iter().filter(|&&x| is_even(x)).cloned().collect();
    println!("Четные числа: {:?}", even_numbers);
    
    // Замыкание с возвращаемым значением
    let name = "Боб";
    let greeter = move || format!("Привет, {}!", name);
    println!("{}", greeter());
}
