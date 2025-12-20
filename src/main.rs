use Proyecto3::generador_3sat::generador_3sat;
use Proyecto3::constructor_3sat::Constructor_3sat;
use Proyecto3::souls::Souls;
use Proyecto3::ra::Ra;
use std::env;

fn main() {

    let args : Vec<String> = env::args().collect();

    let mut constructor = Constructor_3sat::new(args[1].to_string());
    let semilla = args[2].parse::<u64>().expect("Error al parsear semilla");
    let formula = constructor.cargar_datos();
    let mut algoritmo = Ra::new(constructor.k, formula, semilla, constructor.n_var);
    // n_generaciones, max_lifetime, num_almas, num_comunidades
    algoritmo.iniciar(300, 150, 500, 25, args[1].to_string());

    if let Some(bs) = &algoritmo.best_guru {
        let mut a = algoritmo.best_guru.clone().unwrap().solucion;
        println!("Sol: {:?}", a);
        println!("{}", bs.fitness());
        let mut r : u64 = 0;
        for i in 1..a.len() {
            if a[i] == 1 {
                r = (r | (1 << i));
            }
        }
        println!("num: {:x}", r);
    }

//    for n in algoritmo.nirvana {
//        println!("nir: {}", n.fitness());
//    }

}




