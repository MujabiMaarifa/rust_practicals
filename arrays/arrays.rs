fn search(arr, _: v) {
    for a in arr.iter() {
        if arr[a] == _{
            println!("element found");
            return a;
        } else{
            println!("Not found");
        }
    }
}
fn main() {
    let numbers : [i32; 5] = [1,2,3,4,5];

    println!("Element at index 1: {} ", numbers[0]);
    println!("Element at index 2: {} ", numbers[1]);

    for a in numbers.iter() {
        println!("{ }", a);
    }

    //check if value 4 exists in the array
    search(numbers, 4);
}
