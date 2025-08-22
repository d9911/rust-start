// Уровень 8: Экспертный уровень
// Асинхронное программирование, unsafe код, FFI, макросы, продвинутые паттерны

// Декларативный макрос
macro_rules! vec {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}

// Кастомный макрос
macro_rules! print_values {
    ( $( $x:expr ),* ) => {
        $(
            println!("Значение: {:?}", $x);
        )*
    };
}

// Макрос для создания структур
macro_rules! create_person {
    ($name:expr, $age:expr) => {
        Person {
            name: $name.to_string(),
            age: $age,
        }
    };
}

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 8: Экспертный уровень");
    println!("{}", "=".repeat(40));
    
    advanced_patterns();
    unsafe_examples();
    macro_examples();
    println!();
}

// Функция 1: Продвинутые паттерны
fn advanced_patterns() {
    println!("\n🔹 Функция 1: Продвинутые паттерны");
    
    // Паттерн Builder
    let car = CarBuilder::new()
        .brand("Toyota")
        .model("Camry")
        .year(2023)
        .color("Silver")
        .build();
    
    println!("Построенный автомобиль: {}", car);
    
    // Паттерн State
    let mut vending_machine = VendingMachine::new();
    println!("Состояние: {}", vending_machine.state());
    
    vending_machine.insert_coin();
    println!("Состояние: {}", vending_machine.state());
    
    vending_machine.select_product();
    println!("Состояние: {}", vending_machine.state());
    
    vending_machine.dispense();
    println!("Состояние: {}", vending_machine.state());
    
    // Паттерн Observer
    let mut subject = Subject::new();
    let observer1 = Observer::new("Observer 1");
    let observer2 = Observer::new("Observer 2");
    
    subject.attach(observer1);
    subject.attach(observer2);
    
    subject.notify("Важное событие!");
    
    // Паттерн Factory
    let circle = ShapeFactory::create("circle", 5.0);
    let rectangle = ShapeFactory::create("rectangle", 10.0);
    
    println!("Созданная фигура 1: {:?}", circle);
    if let Some(Shape::Circle(radius)) = circle {
        println!("   Радиус круга: {}", radius);
    }
    println!("Созданная фигура 2: {:?}", rectangle);
    if let Some(Shape::Rectangle(size)) = rectangle {
        println!("   Размер прямоугольника: {}", size);
    }
}

// Паттерн Builder
struct Car {
    brand: String,
    model: String,
    year: u32,
    color: String,
}

struct CarBuilder {
    brand: Option<String>,
    model: Option<String>,
    year: Option<u32>,
    color: Option<String>,
}

impl CarBuilder {
    fn new() -> Self {
        CarBuilder {
            brand: None,
            model: None,
            year: None,
            color: None,
        }
    }
    
    fn brand(mut self, brand: &str) -> Self {
        self.brand = Some(brand.to_string());
        self
    }
    
    fn model(mut self, model: &str) -> Self {
        self.model = Some(model.to_string());
        self
    }
    
    fn year(mut self, year: u32) -> Self {
        self.year = Some(year);
        self
    }
    
    fn color(mut self, color: &str) -> Self {
        self.color = Some(color.to_string());
        self
    }
    
    fn build(self) -> Car {
        Car {
            brand: self.brand.unwrap_or_else(|| "Unknown".to_string()),
            model: self.model.unwrap_or_else(|| "Unknown".to_string()),
            year: self.year.unwrap_or(2020),
            color: self.color.unwrap_or_else(|| "White".to_string()),
        }
    }
}

impl std::fmt::Display for Car {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} {} {} ({})", self.year, self.brand, self.model, self.color)
    }
}

// Паттерн State
enum VendingState {
    Idle,
    HasCoin,
    Sold,
}

struct VendingMachine {
    state: VendingState,
}

impl VendingMachine {
    fn new() -> Self {
        VendingMachine {
            state: VendingState::Idle,
        }
    }
    
    fn insert_coin(&mut self) {
        match self.state {
            VendingState::Idle => {
                println!("Монета вставлена");
                self.state = VendingState::HasCoin;
            }
            _ => println!("Монета уже вставлена"),
        }
    }
    
    fn select_product(&mut self) {
        match self.state {
            VendingState::HasCoin => {
                println!("Продукт выбран");
                self.state = VendingState::Sold;
            }
            _ => println!("Сначала вставьте монету"),
        }
    }
    
    fn dispense(&mut self) {
        match self.state {
            VendingState::Sold => {
                println!("Продукт выдан");
                self.state = VendingState::Idle;
            }
            _ => println!("Сначала выберите продукт"),
        }
    }
    
    fn state(&self) -> &str {
        match self.state {
            VendingState::Idle => "Ожидание",
            VendingState::HasCoin => "Монета вставлена",
            VendingState::Sold => "Продукт выбран",
        }
    }
}

// Паттерн Observer
trait ObserverTrait {
    fn update(&self, message: &str);
}

struct Observer {
    name: String,
}

impl Observer {
    fn new(name: &str) -> Self {
        Observer {
            name: name.to_string(),
        }
    }
}

impl ObserverTrait for Observer {
    fn update(&self, message: &str) {
        println!("{} получил уведомление: {}", self.name, message);
    }
}

struct Subject {
    observers: Vec<Box<dyn ObserverTrait>>,
}

impl Subject {
    fn new() -> Self {
        Subject {
            observers: Vec::new(),
        }
    }
    
    fn attach(&mut self, observer: Observer) {
        self.observers.push(Box::new(observer));
    }
    
    fn notify(&self, message: &str) {
        for observer in &self.observers {
            observer.update(message);
        }
    }
}

// Паттерн Factory
#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle(f64),
}

struct ShapeFactory;

impl ShapeFactory {
    fn create(shape_type: &str, size: f64) -> Option<Shape> {
        match shape_type {
            "circle" => Some(Shape::Circle(size)),
            "rectangle" => Some(Shape::Rectangle(size)),
            _ => None,
        }
    }
}

// Функция 2: Unsafe код
fn unsafe_examples() {
    println!("\n🔹 Функция 2: Unsafe код");
    
    // Работа с сырыми указателями
    let mut value = 42;
    let raw_ptr = &mut value as *mut i32;
    
    unsafe {
        println!("Значение через сырой указатель: {}", *raw_ptr);
        *raw_ptr = 100;
        println!("Измененное значение: {}", *raw_ptr);
    }
    
    // Вызов внешних функций (имитация)
    let result = 10 * 2;
    println!("Результат внешней функции: {}", result);
    
    // Статические переменные
    unsafe {
        COUNTER += 1;
        let counter_value = COUNTER;
        println!("Счетчик: {}", counter_value);
    }
    
    // Union
    let mut data = MyUnion { integer: 42 };
    unsafe {
        println!("Union как integer: {}", data.integer);
        data.float = 3.14;
        println!("Union как float: {}", data.float);
    }
}



// Статическая переменная
static mut COUNTER: i32 = 0;

// Union
union MyUnion {
    integer: i32,
    float: f32,
}

// Функция 3: Макросы
fn macro_examples() {
    println!("\n🔹 Функция 3: Макросы");
    
    // Использование декларативных макросов
    let numbers = vec![1, 2, 3, 4, 5];
    println!("Вектор: {:?}", numbers);
    
    let tuple = (1, "hello", 3.14);
    println!("Кортеж: {:?}", tuple);
    
    // Использование процедурных макросов
    let point = Point3D::new(1.0, 2.0, 3.0);
    println!("Точка: {:?}", point);
    println!("Координаты: x={}, y={}, z={}", point.x, point.y, point.z);
    
    // Кастомный макрос
    print_values!(1, 2, 3, 4, 5);
    print_values!("hello", "world", "rust");
    
    // Макрос для создания структур
    let person = create_person!("Алиса", 25);
    println!("Человек: {:?}", person);
    println!("Имя: {}, Возраст: {}", person.name, person.age);
}

// Процедурный макрос (имитация)
#[derive(Debug)]
struct Point3D {
    x: f64,
    y: f64,
    z: f64,
}

impl Point3D {
    fn new(x: f64, y: f64, z: f64) -> Self {
        Point3D { x, y, z }
    }
}

#[derive(Debug)]
struct Person {
    name: String,
    age: u32,
}


