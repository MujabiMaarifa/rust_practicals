use std::collections::HashMap;


fn main() {
    let team_name= String::from("Blue");
    let team_score = String::from("color");
    
    let mut map = HashMap::new();
    map.insert(team_name, team_score);
    println!("{map:?}");
    println!("Hello, world!");
}
