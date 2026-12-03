trait Animal {
    fn make_sound(&self);
}
struct Dog;
impl Animal for Dog {
    fn make_sound(&self) {
        println!("woof");
    }
}
struct Cat;
impl Animal for Cat {
    fn make_sound(&self) {
        println!("Meow");
    }
}
struct Cow;
impl Animal for Cow {
    fn make_sound(&self) {
        println!("Moo");
    }
}
struct Snake;
impl Animal for Snake {
    fn make_sound(&self) {
        println!("Hisses");
    }
}

fn main() {
    let animal: &dyn Animal = &Dog;
    println!("{ }", animal);
}
