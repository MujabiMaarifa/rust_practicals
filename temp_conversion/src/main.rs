// a program that converts temperatures to degrees celcious and to fanherit
fn temp_to_celcius(fan: f32) -> f32 {
    (fan - 32.0) / 1.8
}

fn temp_to_farenheit(cel: f32) -> f32 {
    (cel * 1.8) + 32.0
}

fn main() {
    let x = 132.0;
    let y = temp_to_celcius(x);
    let z = temp_to_farenheit(55.555557);
    println!("The temp in fahrenheit is: {x}, and to celcius: {}", y);
    
    println!("\nThe temp in celcius is: {}, and to fahrenheit: {}", y, z);
    //println!("Hello, world!");
}
