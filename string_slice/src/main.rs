//write a function that takes a string of words separated by spaces and returns the first word it
//finds in that string. If the function doesn't find space in the string the whole string must be
//one word, so the entire string should be returned


fn main() {
    let my_string = String::from("hello world");

    let word = first_word(&my_string[..]);

    println!("The first word is: {}", word);
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for(i, &item) in bytes.iter().enumerate() {
        if item == b' '{
            return &[..i];
        }
    }
    &s[..]
}


