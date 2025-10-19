use std::collections::HashMap;

pub fn run_examples() {
    let mut map = HashMap::new();
    let n1 = String::from("1");
    let n2 = String::from("2");
    let n3 = String::from("3");

    map.insert(n1, 1);
    map.insert(n2, 2);
    map.insert(n3, 3);

    println!("{:?}", map)
}
