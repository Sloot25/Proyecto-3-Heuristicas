use std::fs::read_to_string;

pub struct Constructor_3sat {
    archivo : String,
    pub k : usize,
    pub n_var : usize,
}

impl Constructor_3sat {
    pub fn new(archivo : String) -> Self {
        Constructor_3sat {
            archivo,
            k : 0,
            n_var : 0,
        }
    }

    pub fn cargar_datos(&mut self) -> Vec<i64> {
        let contenido: String = read_to_string(self.archivo.clone()).unwrap();
        let lineas: Vec<&str> = contenido.lines().collect();
        let mut formula: Vec<i64> = Vec::new();
        self.k = lineas.len();

        let mut variable_counter: usize =  0;
        let mut variables : Vec<bool> = vec![false; self.k];
        
        for linea in lineas.iter(){
            let datos: Vec<&str> = linea.split(",").collect();
            for e in datos.iter() {
                let numero = e.parse::<i64>().unwrap();
                formula.push(numero);
                let n1 = numero.abs();
                variables[n1 as usize] = true;
            }
        }

        for v in variables {
            if v == true {
                variable_counter += 1;
            }
        }

        self.n_var = variable_counter + 1;
        println!("k: {}", self.k);
        return formula;
    }
}
