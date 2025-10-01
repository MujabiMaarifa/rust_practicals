//fibonacci of fth values using the recursive method

fn fibonacci(n: u32) -> u64 {
    if n <= 1 {
        n as u64 
    } else {
        fibonacci(n - 1) + fibonacci(n -2)
    }

}

fn main() {
    let x = 20;

    for i in 0..x {
        println!("{}", fibonacci(i));
    }

}
