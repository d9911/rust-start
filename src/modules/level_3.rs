// Уровень 3: Циклы и итерации
// for, while, loop, итераторы

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 3: Циклы и итерации");
    println!("{}", "=".repeat(40));
    
    for_loops();
    while_loops();
    iterators();
    println!();
}

// Функция 1: Циклы for
fn for_loops() {
    println!("\n🔹 Функция 1: Циклы for");
    
    // Цикл по диапазону
    println!("Счет от 1 до 5:");
    for i in 1..=5 {
        print!("{} ", i);
    }
    println!();
    
    // Цикл по диапазону с шагом (используя filter)
    println!("Четные числа от 0 до 10:");
    for i in 0..=10 {
        if i % 2 == 0 {
            print!("{} ", i);
        }
    }
    println!();
    
    // Цикл в обратном порядке
    println!("Обратный счет от 5 до 1:");
    for i in (1..=5).rev() {
        print!("{} ", i);
    }
    println!();
    
    // Цикл по элементам массива
    let fruits = ["яблоко", "банан", "апельсин"];
    println!("Фрукты:");
    for fruit in fruits.iter() {
        println!("  - {}", fruit);
    }
    
    // Цикл с индексом
    println!("Фрукты с индексами:");
    for (index, fruit) in fruits.iter().enumerate() {
        println!("  {}: {}", index, fruit);
    }
    
    // Цикл по символам строки
    let word = "Rust";
    println!("Символы в слове '{}':", word);
    for ch in word.chars() {
        print!("{} ", ch);
    }
    println!();
}

// Функция 2: Циклы while
fn while_loops() {
    println!("\n🔹 Функция 2: Циклы while");
    
    // Простой while цикл
    let mut count = 0;
    println!("Счетчик до 3:");
    while count < 3 {
        print!("{} ", count);
        count += 1;
    }
    println!();
    
    // While с условием
    let mut number = 10;
    println!("Деление на 2:");
    while number > 0 {
        print!("{} ", number);
        number /= 2;
    }
    println!();
    
    // While с break
    let mut attempts = 0;
    println!("Поиск случайного числа больше 7:");
    loop {
        attempts += 1;
        let random_num = (attempts * 3) % 10; // Имитация случайного числа
        
        if random_num > 7 {
            println!("Найдено число {} за {} попыток", random_num, attempts);
            break;
        }
        
        if attempts > 10 {
            println!("Превышено количество попыток");
            break;
        }
    }
}

// Функция 3: Итераторы
fn iterators() {
    println!("\n🔹 Функция 3: Итераторы");
    
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    
    // Фильтрация
    let even_numbers: Vec<i32> = numbers.iter()
        .filter(|&x| x % 2 == 0)
        .cloned()
        .collect();
    println!("Четные числа: {:?}", even_numbers);
    
    // Преобразование (map)
    let doubled: Vec<i32> = numbers.iter()
        .map(|x| x * 2)
        .collect();
    println!("Удвоенные числа: {:?}", doubled);
    
    // Сумма
    let sum: i32 = numbers.iter().sum();
    println!("Сумма всех чисел: {}", sum);
    
    // Максимум и минимум
    let max = numbers.iter().max();
    let min = numbers.iter().min();
    println!("Максимум: {:?}, Минимум: {:?}", max, min);
    
    // Поиск элемента
    let found = numbers.iter().find(|&&x| x > 5);
    println!("Первое число больше 5: {:?}", found);
    
    // Проверка условий
    let all_positive = numbers.iter().all(|&x| x > 0);
    let any_negative = numbers.iter().any(|&x| x < 0);
    println!("Все числа положительные: {}", all_positive);
    println!("Есть отрицательные числа: {}", any_negative);
    
    // Цепочка операций
    let result: Vec<i32> = numbers.iter()
        .filter(|&&x| x % 2 == 0)  // Только четные
        .map(|x| x * x)           // Возвести в квадрат
        .filter(|&x| x > 10)      // Больше 10
        .collect();
    println!("Четные числа в квадрате больше 10: {:?}", result);
}
