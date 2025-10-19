pub fn run_examples (){
    println!("📚 codewars 8 : Функции и модули");
    // Демонстрируем функцию find_average
    let numbers = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    println!("\n📈 Демонстрация функции find_average:");
    println!("   Среднее значение [1.0, 2.0, 3.0, 4.0, 5.0]: {:.2}", find_average(&numbers));

}


fn find_average(slice: &[f64]) -> f64 {
    match slice.len() {
        0 => 0.0,
        n => slice.iter().copied().sum::<f64>() / n as f64,
    }
} 