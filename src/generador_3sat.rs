use std::fs::OpenOptions;
use std::io::Write;
use std::io;

use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;


pub fn generador_3sat( n_clausulas : usize, n_variables : usize, ruta: &str, semilla : u64) -> io::Result<()>{
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(ruta)?;

    let mut rng = StdRng::seed_from_u64(semilla);
    
    for _ in 0..n_clausulas {
        let x1 = rng.random_range(1..n_variables+1);
        let x2 = rng.random_range(1..n_variables+1);
        let x3 = rng.random_range(1..n_variables+1);

        let f1 = if rng.random_range(0.0..1.0) < 0.5 {
            format!("{}",x1)
        } else {
            format!("-{}",x1)
        };
        let f2 = if rng.random_range(0.0..1.0) < 0.3 {
            format!("{}", x2)
        } else {
            format!("-{}", x2)
        };
        let f3 = if rng.random_range(0.0..1.0) < 0.3 {
            format!("{}", x3) 
        } else {
            format!("-{}", x3)
        };

        let clausula = format!("{},{},{}\n", f1, f2, f3);
        file.write_all(clausula.as_bytes())?;
    }
    Ok(())
}
