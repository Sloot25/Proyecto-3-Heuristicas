use Proyecto3::constructor_3sat::Constructor_3sat;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut constructor = Constructor_3sat::new(args[1].clone());
    let v = constructor.cargar_datos();
    println!("{:?}", v);
    
}
