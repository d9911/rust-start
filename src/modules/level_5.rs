// Уровень 5: Структуры и перечисления
// struct, enum, методы, реализации

pub fn run_examples() {
    println!("📚 УРОВЕНЬ 5: Структуры и перечисления");
    println!("{}", "=".repeat(40));
    
    structs_examples();
    enums_examples();
    methods_examples();
    println!();
}

// Функция 1: Структуры
fn structs_examples() {
    println!("\n🔹 Функция 1: Структуры");
    
    // Простая структура
    let point = Point { x: 10, y: 20 };
    println!("Точка: ({}, {})", point.x, point.y);
    
    // Структура с методами
    let rect = Rectangle {
        width: 30,
        height: 20,
    };
    println!("Прямоугольник: {}x{}", rect.width, rect.height);
    println!("Площадь: {}", rect.area());
    println!("Периметр: {}", rect.perimeter());
    println!("Это квадрат? {}", rect.is_square());
    
    // Структура с вложенными структурами
    let person = Person {
        name: String::from("Алиса"),
        age: 25,
        address: Address {
            street: String::from("Главная ул."),
            city: String::from("Москва"),
            zip: String::from("123456"),
        },
    };
    println!("Человек: {} ({} лет)", person.name, person.age);
    println!("Адрес: {}, {}, {}", person.address.street, person.address.city, person.address.zip);
    
    // Структура с опциональными полями
    let user1 = User {
        id: 1,
        name: String::from("Боб"),
        email: Some(String::from("bob@example.com")),
        phone: None,
    };
    let user2 = User {
        id: 2,
        name: String::from("Чарли"),
        email: None,
        phone: Some(String::from("+1234567890")),
    };
    
    println!("Пользователь 1: {}", user1.display_info());
    println!("Пользователь 2: {}", user2.display_info());
}

// Простая структура
struct Point {
    x: i32,
    y: i32,
}

// Структура с методами
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    
    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
    
    fn is_square(&self) -> bool {
        self.width == self.height
    }
}

// Вложенные структуры
struct Address {
    street: String,
    city: String,
    zip: String,
}

struct Person {
    name: String,
    age: u32,
    address: Address,
}

// Структура с опциональными полями
struct User {
    id: u32,
    name: String,
    email: Option<String>,
    phone: Option<String>,
}

impl User {
    fn display_info(&self) -> String {
        let mut info = format!("ID: {}, Имя: {}", self.id, self.name);
        
        if let Some(ref email) = self.email {
            info.push_str(&format!(", Email: {}", email));
        }
        
        if let Some(ref phone) = self.phone {
            info.push_str(&format!(", Телефон: {}", phone));
        }
        
        info
    }
}

// Функция 2: Перечисления
fn enums_examples() {
    println!("\n🔹 Функция 2: Перечисления");
    
    // Простое перечисление
    let direction = Direction::North;
    println!("Направление: {}", direction.to_string());
    
    // Демонстрируем все направления
    let directions = [Direction::North, Direction::South, Direction::East, Direction::West];
    println!("Все направления:");
    for dir in &directions {
        println!("  - {}", dir.to_string());
    }
    
    // Перечисление с данными
    let message = Message::Move { x: 10, y: 20 };
    let quit = Message::Quit;
    let write = Message::Write(String::from("Привет, Rust!"));
    let change_color = Message::ChangeColor(255, 128, 0);
    
    println!("Сообщение: {:?}", message);
    println!("Выход: {:?}", quit);
    println!("Запись: {:?}", write);
    println!("Смена цвета: {:?}", change_color);
    
    // Перечисление с методами
    let shape1 = Shape::Circle(5.0);
    let shape2 = Shape::Rectangle(10.0, 5.0);
    let shape3 = Shape::Triangle(3.0, 4.0, 5.0);
    
    println!("Площадь круга: {:.2}", shape1.area());
    println!("Площадь прямоугольника: {:.2}", shape2.area());
    println!("Площадь треугольника: {:.2}", shape3.area());
    
    // Обработка перечислений с match
    process_message(message);
    process_message(quit);
    process_message(write);
    process_message(change_color);
}

// Простое перечисление
#[derive(Debug)]
enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    fn to_string(&self) -> &str {
        match self {
            Direction::North => "Север",
            Direction::South => "Юг",
            Direction::East => "Восток",
            Direction::West => "Запад",
        }
    }
}

// Перечисление с данными
#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

// Перечисление с методами
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
            Shape::Rectangle(width, height) => width * height,
            Shape::Triangle(a, b, c) => {
                // Формула Герона
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Получена команда выхода"),
        Message::Move { x, y } => println!("Перемещение в точку ({}, {})", x, y),
        Message::Write(text) => println!("Запись текста: {}", text),
        Message::ChangeColor(r, g, b) => println!("Смена цвета на RGB({}, {}, {})", r, g, b),
    }
}

// Функция 3: Методы и реализации
fn methods_examples() {
    println!("\n🔹 Функция 3: Методы и реализации");
    
    // Создание экземпляров
    let mut bank_account = BankAccount::new("Алиса", 1000.0);
    let mut savings = SavingsAccount::new("Боб", 500.0, 0.05);
    
    // Использование методов
    println!("Баланс {}: ${:.2}", bank_account.owner, bank_account.balance());
    
    bank_account.deposit(500.0);
    println!("После пополнения: ${:.2}", bank_account.balance());
    
    match bank_account.withdraw(200.0) {
        Ok(amount) => println!("Снято: ${:.2}", amount),
        Err(e) => println!("Ошибка: {}", e),
    }
    
    // Работа со сберегательным счетом
    println!("Баланс сбережений {}: ${:.2}", savings.owner(), savings.balance());
    savings.add_interest();
    println!("После начисления процентов: ${:.2}", savings.balance());
    
    // Использование трейтов
    let shapes: Vec<Box<dyn Drawable>> = vec![
        Box::new(DrawableCircle { radius: 5.0 }),
        Box::new(DrawableRectangle { width: 10.0, height: 5.0 }),
    ];
    
    for shape in shapes {
        shape.draw();
    }
}

// Банковский счет
struct BankAccount {
    owner: String,
    balance: f64,
}

impl BankAccount {
    fn new(owner: &str, initial_balance: f64) -> Self {
        BankAccount {
            owner: owner.to_string(),
            balance: initial_balance,
        }
    }
    
    fn balance(&self) -> f64 {
        self.balance
    }
    
    fn deposit(&mut self, amount: f64) {
        if amount > 0.0 {
            self.balance += amount;
        }
    }
    
    fn withdraw(&mut self, amount: f64) -> Result<f64, String> {
        if amount > self.balance {
            Err("Недостаточно средств".to_string())
        } else {
            self.balance -= amount;
            Ok(amount)
        }
    }
}

// Сберегательный счет
struct SavingsAccount {
    account: BankAccount,
    interest_rate: f64,
}

impl SavingsAccount {
    fn new(owner: &str, initial_balance: f64, interest_rate: f64) -> Self {
        SavingsAccount {
            account: BankAccount::new(owner, initial_balance),
            interest_rate,
        }
    }
    
    fn add_interest(&mut self) {
        let interest = self.account.balance() * self.interest_rate;
        self.account.deposit(interest);
    }
    
    fn owner(&self) -> &str {
        &self.account.owner
    }
    
    fn balance(&self) -> f64 {
        self.account.balance()
    }
}

// Трейт для рисования
trait Drawable {
    fn draw(&self);
}

struct DrawableCircle {
    radius: f64,
}

struct DrawableRectangle {
    width: f64,
    height: f64,
}

impl Drawable for DrawableCircle {
    fn draw(&self) {
        println!("Рисуем круг с радиусом {}", self.radius);
    }
}

impl Drawable for DrawableRectangle {
    fn draw(&self) {
        println!("Рисуем прямоугольник {}x{}", self.width, self.height);
    }
}
