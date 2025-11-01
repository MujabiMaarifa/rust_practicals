//create atongue twister and find how many times a word exists in a tongue twister
//solution
//use hashmap to store key as words and value as count that is incremented to find how many times a
//word exists


use std::collections::HashMap;

fn main() {
    let text = "if can Tie can tie a tie why can't i tie a tie the way Tie ties the tie";

    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        //count stores the mutable reference returned by the or_insert method (&mut V) on the key 
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("{map:?}");
}
