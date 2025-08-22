// Уровень 7: Продвинутые концепции
// Трейты, дженерики, lifetimes, макросы

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 7: Продвинутые концепции");
    println!("{}", "=".repeat(40));
    
    traits_examples();
    generics_examples();
    lifetimes_examples();
    println!();
}

// Функция 1: Трейты
fn traits_examples() {
    println!("\n🔹 Функция 1: Трейты");
    
    // Использование трейтов
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 5.0 }),
        Box::new(Rectangle { width: 10.0, height: 5.0 }),
        Box::new(Triangle { a: 3.0, b: 4.0, c: 5.0 }),
    ];
    
    for shape in shapes {
        println!("Площадь: {:.2}, Периметр: {:.2}", shape.area(), shape.perimeter());
        shape.describe();
    }
    
    // Трейты как параметры
    let numbers = vec![1, 2, 3, 4, 5];
    let sum = sum_all_items(&numbers);
    println!("Сумма чисел: {:?}", sum);
    
    let words = vec!["hello", "world", "rust"];
    let concatenated = concatenate_all_items(&words);
    println!("Объединенная строка: {}", concatenated);
    
    // Реализация трейтов для стандартных типов
    let point1 = Point2D { x: 1.0, y: 2.0 };
    let point2 = Point2D { x: 3.0, y: 4.0 };
    let distance = point1.distance_to(&point2);
    println!("Расстояние между точками: {:.2}", distance);
    
    // Трейты с ассоциированными типами
    let calculator = CalculatorImpl;
    let result = calculator.calculate(10, 5);
    println!("Результат вычисления: {:?}", result);
}

// Базовый трейт для фигур
trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
    fn describe(&self) {
        println!("Это фигура");
    }
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

struct Triangle {
    a: f64,
    b: f64,
    c: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    
    fn perimeter(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }
    
    fn describe(&self) {
        println!("Это круг с радиусом {}", self.radius);
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
    
    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
    
    fn describe(&self) {
        println!("Это прямоугольник {}x{}", self.width, self.height);
    }
}

impl Shape for Triangle {
    fn area(&self) -> f64 {
        let s = (self.a + self.b + self.c) / 2.0;
        (s * (s - self.a) * (s - self.b) * (s - self.c)).sqrt()
    }
    
    fn perimeter(&self) -> f64 {
        self.a + self.b + self.c
    }
    
    fn describe(&self) {
        println!("Это треугольник со сторонами {}, {}, {}", self.a, self.b, self.c);
    }
}

// Трейт с ассоциированными типами
trait Calculator {
    type Output;
    fn calculate(&self, a: i32, b: i32) -> Self::Output;
}

struct CalculatorImpl;

impl Calculator for CalculatorImpl {
    type Output = i32;
    
    fn calculate(&self, a: i32, b: i32) -> i32 {
        a + b
    }
}

// Трейт как параметр функции
trait Summable {
    type Output;
    fn sum(&self) -> Self::Output;
}

impl Summable for Vec<i32> {
    type Output = i32;
    fn sum(&self) -> i32 {
        self.iter().sum()
    }
}

impl Summable for Vec<&str> {
    type Output = String;
    fn sum(&self) -> String {
        self.join("")
    }
}

fn sum_all_items<T: Summable>(items: &T) -> T::Output {
    items.sum()
}

fn concatenate_all_items(items: &Vec<&str>) -> String {
    items.join(" ")
}

// Трейт для геометрических объектов
trait Distance {
    fn distance_to(&self, other: &Self) -> f64;
}

struct Point2D {
    x: f64,
    y: f64,
}

impl Distance for Point2D {
    fn distance_to(&self, other: &Point2D) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

// Функция 2: Дженерики
fn generics_examples() {
    println!("\n🔹 Функция 2: Дженерики");
    
    // Дженерик структура
    let int_pair = Pair::new(1, 2);
    let string_pair = Pair::new("hello", "world");
    let float_pair = Pair::new(3.14, 2.71);
    
    println!("Целочисленная пара: {}", int_pair);
    println!("Строковая пара: {}", string_pair);
    println!("Числовая пара: {}", float_pair);
    
    // Дженерик функции
    let max_int = find_max(&[1, 5, 3, 9, 2]);
    let max_float = find_max_float(&[1.5, 2.7, 0.8, 3.2]);
    let max_string = find_max(&["apple", "banana", "cherry"]);
    
    println!("Максимум чисел: {:?}", max_int);
    println!("Максимум дробных: {:?}", max_float);
    println!("Максимум строк: {:?}", max_string);
    
    // Дженерик с ограничениями
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled = multiply_all(&numbers, 2);
    println!("Удвоенные числа: {:?}", doubled);
    
    let floats = vec![1.5, 2.5, 3.5];
    let tripled = multiply_all(&floats, 3.0);
    println!("Утроенные числа: {:?}", tripled);
    
    // Дженерик с несколькими типами
    let mixed = MixedPair::new(42, "answer");
    println!("Смешанная пара: {}", mixed);
    
    // Дженерик с трейтами
    let container = Container::new("Hello, Rust!");
    println!("Контейнер: {}", container);
    println!("Длина: {}", container.len());
}

// Дженерик структура
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Pair { first, second }
    }
}

impl<T: std::fmt::Display> std::fmt::Display for Pair<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "({}, {})", self.first, self.second)
    }
}

// Дженерик функция
fn find_max<T: PartialOrd + std::cmp::Ord>(items: &[T]) -> Option<&T> {
    items.iter().max()
}

// Отдельная функция для float
fn find_max_float(items: &[f64]) -> Option<&f64> {
    items.iter().max_by(|a, b| a.partial_cmp(b).unwrap())
}

// Дженерик с ограничениями
fn multiply_all<T>(items: &[T], factor: T) -> Vec<T>
where
    T: Copy + std::ops::Mul<Output = T>,
{
    items.iter().map(|&item| item * factor).collect()
}

// Дженерик с несколькими типами
struct MixedPair<T, U> {
    first: T,
    second: U,
}

impl<T, U> MixedPair<T, U> {
    fn new(first: T, second: U) -> Self {
        MixedPair { first, second }
    }
}

impl<T: std::fmt::Display, U: std::fmt::Display> std::fmt::Display for MixedPair<T, U> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "({}, {})", self.first, self.second)
    }
}

// Дженерик с трейтами
struct Container<T> {
    value: T,
}

impl<T> Container<T> {
    fn new(value: T) -> Self {
        Container { value }
    }
}

impl<T: std::fmt::Display> std::fmt::Display for Container<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Container({})", self.value)
    }
}

impl<T> Container<T> {
    fn len(&self) -> usize {
        std::mem::size_of::<T>()
    }
}

// Функция 3: Времена жизни (lifetimes)
fn lifetimes_examples() {
    println!("\n🔹 Функция 3: Времена жизни (lifetimes)");
    
    // Простые времена жизни
    let string1 = String::from("длинная строка");
    let string2 = "xyz";
    
    let result = longest(&string1, string2);
    println!("Самая длинная строка: {}", result);
    
    // Времена жизни в структурах
    let novel = String::from("Зов Ктулху. Ктулху фхтагн.");
    let first_sentence = novel.split('.').next().expect("Не удалось найти предложение");
    
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
    
    println!("Отрывок: {}", excerpt.part);
    println!("Уровень важности: {}", excerpt.level());
    
    // Времена жизни в методах
    let mut analyzer = StringAnalyzer::new();
    analyzer.add_string("первая строка");
    analyzer.add_string("вторая строка");
    analyzer.add_string("третья строка");
    
    let longest = analyzer.get_longest();
    println!("Самая длинная строка в анализаторе: {}", longest);
    
    // Статические времена жизни
    let static_str = get_static_string();
    println!("Статическая строка: {}", static_str);
}

// Функция с временами жизни
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// Структура с временами жизни
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
}

// Структура с временами жизни в методах
struct StringAnalyzer<'a> {
    strings: Vec<&'a str>,
}

impl<'a> StringAnalyzer<'a> {
    fn new() -> Self {
        StringAnalyzer { strings: Vec::new() }
    }
    
    fn add_string(&mut self, s: &'a str) {
        self.strings.push(s);
    }
    
    fn get_longest(&self) -> &'a str {
        self.strings.iter().max_by_key(|s| s.len()).unwrap_or(&"")
    }
}

// Функция со статическим временем жизни
fn get_static_string() -> &'static str {
    "Это статическая строка"
}
