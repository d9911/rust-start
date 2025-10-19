// Уровень 2: Условные конструкции
// if/else, match, сравнения и логические операции

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 2: Условные конструкции");
    println!("{}", "=".repeat(40));

    if_else_examples();
    match_examples();
    logical_operations();
    println!();
}

// Функция 1: if/else конструкции
fn if_else_examples() {
    println!("\n🔹 Функция 1: if/else конструкции");

    let number = 7;

    // Простое условие
    if number > 5 {
        println!("Число {} больше 5", number);
    }

    // if/else
    if number % 2 == 0 {
        println!("Число {} четное", number);
    } else {
        println!("Число {} нечетное", number);
    }

    // if/else if/else
    if number < 0 {
        println!("Число {} отрицательное", number);
    } else if number == 0 {
        println!("Число равно нулю");
    } else {
        println!("Число {} положительное", number);
    }

    // Использование if как выражения
    let result = if number > 10 {
        "большое"
    } else if number > 5 {
        "среднее"
    } else {
        "маленькое"
    };
    println!("Число {} - {}", number, result);

    // && = «и» (оба условия должны быть истинны).
    let result = if number > 5 && number <= 10 {
        "между 6 и 10"
    } else if number > 10 {
        "больше 10"
    } else {
        "5 или меньше"
    };
    println!("2.1.5 Число {} - {}", number, result);

    //     || = «или» (достаточно одного истинного условия).
    let number = 3;

    let result = if number == 0 || number == 1 {
        "особый случай"
    } else if number > 1 {
        "положительное"
    } else {
        "отрицательное"
    };

    println!("Число {} - {}", number, result);



    let number = 15;
    // Смешанный пример (И + ИЛИ)
    let result = if (number > 10 && number < 20) || number == 0 {
        "либо от 11 до 19, либо ноль"
    } else {
        "что-то другое"
    };
    println!("Число {} - {}", number, result);


}

// Функция 2: Match выражения
fn match_examples() {
    println!("\n🔹 Функция 2: Match выражения");

    let value = 3;

    // Простой match
    match value {
        1 => println!("Один"),
        2 => println!("Два"),
        3 => println!("Три"),
        _ => println!("Другое число"),
    }

    // Match с диапазонами
    let score = 85;
    let grade = match score {
        90..=100 => "A",
        80..=89 => "B",
        70..=79 => "C",
        60..=69 => "D",
        _ => "F",
    };
    println!("Оценка за {} баллов: {}", score, grade);

    // Match с множественными паттернами
    let day = "понедельник";
    match day {
        "понедельник" | "вторник" | "среда" | "четверг" | "пятница" =>
        {
            println!("{} - рабочий день", day);
        }
        "суббота" | "воскресенье" => {
            println!("{} - выходной день", day);
        }
        _ => {
            println!("Неизвестный день: {}", day);
        }
    }

    // Match с привязкой значений
    let point = (2, 3);
    match point {
        (0, 0) => println!("Точка в начале координат"),
        (0, y) => println!("Точка на оси Y: y = {}", y),
        (x, 0) => println!("Точка на оси X: x = {}", x),
        (x, y) => println!("Точка в координатах: ({}, {})", x, y),
    }
}

// Функция 3: Логические операции
fn logical_operations() {
    println!("\n🔹 Функция 3: Логические операции");

    let a = true;
    let b = false;

    println!("a = {}, b = {}", a, b);
    println!("a && b (И): {}", a && b);
    println!("a || b (ИЛИ): {}", a || b);
    println!("!a (НЕ): {}", !a);
    println!("!b (НЕ): {}", !b);

    // Короткое замыкание
    let x = 5;
    let y = 0;

    // В Rust используется короткое замыкание
    let result1 = x > 0 && y > 0;
    let result2 = x > 0 || y > 0;

    println!("x = {}, y = {}", x, y);
    println!("x > 0 && y > 0: {}", result1);
    println!("x > 0 || y > 0: {}", result2);

    // Сравнения
    let num1 = 10;
    let num2 = 20;

    println!("{} == {}: {}", num1, num2, num1 == num2);
    println!("{} != {}: {}", num1, num2, num1 != num2);
    println!("{} < {}: {}", num1, num2, num1 < num2);
    println!("{} > {}: {}", num1, num2, num1 > num2);
    println!("{} <= {}: {}", num1, num2, num1 <= num2);
    println!("{} >= {}: {}", num1, num2, num1 >= num2);
}
