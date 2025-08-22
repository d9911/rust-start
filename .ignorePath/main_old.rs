// 🔹 Глобальная константа (компилятор подставляет значение на этапе компиляции)
const MAX_POINTS: u32 = 100_000;

// 🔹 Статическая переменная (хранится всё время жизни программы)
static APP_NAME: &str = "Rust Demo";

fn main() {
    println!("Const: {}, Static: {}", MAX_POINTS, APP_NAME);

    // 1️⃣ Неизменяемая переменная (immutable)
    let x = 42; // тип выведен автоматически -> i32
    println!("Immutable let: {}", x);

    // 2️⃣ Изменяемая переменная (mutable)
    let mut y = 10; // можно менять значение
    y += 5;
    println!("Mutable let mut: {}", y);

    // 3️⃣ Явное указание типа
    let z: f64 = 3.14;
    println!("Explicit type: {}", z);

    // 4️⃣ Теневая переменная (shadowing)
    let shadow = "hello";
    let shadow = shadow.len(); // теперь shadow -> usize
    println!("Shadowing: {}", shadow);

    // 🔹 Примеры разных типов

    // 🔸 Целые числа
    let a: i8 = -128;
    let b: u8 = 255; // очень узкий диапазон (байты)
    let c: i32 = 1000; // стандартный выбор
    let d: u32 = 5000;
    let e: i64 = -123456789;
    let f: u64 = 123456789;
    let g: isize = -1; // зависит от архитектуры (32/64 бит)
    let h: usize = 1;  // тоже зависит от архитектуры

    // 🔸 Числа с плавающей точкой
    let pi: f32 = 3.14;      // экономит память, но теряет точность
    let tau = 6.28_f64;      // суффикс указывает тип (f64 — стандартный выбор)

    // 🔸 Логический тип
    let is_ok: bool = true;  // всегда только true/false

    // 🔸 Символ
    let smile: char = '😎';  // Unicode-символ (4 байта)

    // 🔸 Строки
    let s1: &str = "Rust";                // строковый срез (&str)
    let s2: String = String::from("Lang"); // объект String

    // 🔸 Кортеж
    let tup: (i32, f64, &str) = (1, 3.14, "tuple");

    // 🔸 Массив (фиксированный размер)
    let arr: [i32; 3] = [1, 2, 3];

    // 🔸 Вектор (динамический массив)
    let mut vec: Vec<i32> = Vec::new();
    vec.push(10);
    vec.push(20);

    // 🔸 Срез (часть массива или вектора)
    let slice: &[i32] = &arr[0..2];

    // 🔸 Option (значение или None)
    let some_val: Option<i32> = Some(5);
    let none_val: Option<i32> = None;

    // 🔸 Result (успех или ошибка)
    let ok: Result<i32, &str> = Ok(200);
    let err: Result<i32, &str> = Err("Something went wrong");

    // 🔸 Unit type (пустой тип, аналог void)
    let unit: () = ();

    // 📌 Вывод всех значений
    println!(
        "Integers: a={}, b={}, c={}, d={}, e={}, f={}, g={}, h={}",
        a, b, c, d, e, f, g, h
    );
    println!("Floats: pi={}, tau={}", pi, tau);
    println!("Bool: {}", is_ok);
    println!("Char: {}", smile);
    println!("Strings: {} {}", s1, s2);
    println!("Tuple: {:?}", tup);
    println!("Array: {:?}", arr);
    println!("Vector: {:?}", vec);
    println!("Slice: {:?}", slice);
    println!("Option: {:?} / {:?}", some_val, none_val);
    println!("Result: {:?} / {:?}", ok, err);
    println!("Unit: {:?}", unit);
}
