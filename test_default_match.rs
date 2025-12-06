fn main() {
    let x = 42;
    
    match x {
        1 => println!("one"),
        2 => println!("two"),
        default => println!("default: {}", default),  // 使用default代替_
    }
    
    // 测试更复杂的模式
    let option = Some(5);
    match option {
        Some(val) => println!("Got value: {}", val),
        default => println!("Got default: {:?}", default),
    }
    
    // 测试结构体匹配
    let point = (1, 2);
    match point {
        (0, 0) => println!("origin"),
        (x, 0) => println!("x axis: {}", x),
        (0, y) => println!("y axis: {}", y),
        default => println!("other point: {:?}", default),
    }
}