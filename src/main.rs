fn main() {
    let config_max =Some(5);

    let num = 4;

    match config_max {
        Some(max) => println!("Max value is: {}" , max),
        _ => ()
    }
    // println!("{:?}" , add(Some(32)));

    // using if let

    if let Some(max) = config_max {
        println!("Max value is: {}" , max)
    } else {
        println!("No max value provided")
    }
}

fn add(num:Option<i32>) -> Option<i32> {

    match num {
        None => None,
        Some(i) => Some(i+1),        
    }
}
