use Proyecto3::constructor_3sat::Constructor_3sat;
use Proyecto3::souls::Souls;
use Proyecto3::ra::Ra;
use std::env;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let args : Vec<String> = env::args().collect();

    let mut constructor = Constructor_3sat::new(args[1].to_string());
    let semilla_inicial = args[2].parse::<u64>().expect("Error al parsear la semilla ");
    let semilla_final = args[3].parse::<u64>().expect("Error al parsear la semilla");
    let formula = constructor.cargar_datos();
    
    let semillas_q : VecDeque<u64> = (semilla_inicial..semilla_final).collect();
    let cola = Arc::new(Mutex::new(semillas_q));
    let mut handles = Vec::new();

    for _i in 0..10 {
        let cola_2 = Arc::clone(&cola);
        let formula_aux = formula.clone();
        let n_var = constructor.n_var.clone();
        let nombre_archivo = args[1].to_string();
        let handle = thread::spawn(move || {
            loop {
                let semilla_opt;
                {
                    let mut cola_block = cola_2.lock().unwrap();
                    semilla_opt = cola_block.pop_front();
                    
                }
                if let Some(semilla) = semilla_opt {
                    let mut algoritmo = Ra::new(constructor.k, formula_aux.clone(), semilla, n_var.clone());
                    
                    algoritmo.iniciar(300, 150,500,25, nombre_archivo.clone());
                    if let Some(bs) = &algoritmo.best_guru {
                        let mut a = algoritmo.best_guru.clone().unwrap().solucion;
                        a.remove(0);
                        println!("Sol: {:?}", a);
                        println!("Fit Sol: {} semilla: {}", bs.fitness(), semilla);
                        
                    }
                } else {
                    break;
                }
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    
}
