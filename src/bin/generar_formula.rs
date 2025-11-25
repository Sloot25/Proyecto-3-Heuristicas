use Proyecto3::generador_3sat::generador_3sat;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let clausulas = args[1].parse::<usize>().expect("Error al parsear clausulas");
    let variables = args[2].parse::<usize>().expect("Error al parsear las variables");
    let semilla = args[4].parse::<u64>().expect("Error al parsear la semilla");
    let _ = generador_3sat(clausulas, variables, &args[3], semilla);
} 
