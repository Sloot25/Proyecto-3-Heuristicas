use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

#[derive(Clone, Debug)]
pub struct Souls {
    formula: Vec<i64>,
    pub solucion: Vec<u32>,
    pub karma: f64,
    k : usize,
    rng : StdRng,
    n_var: usize,
    pub karma_anterior : f64,
    pub mismo_karma: u64,
    pub edad_maximo: f64,
    pub id: usize,
}

impl PartialEq for Souls {
    fn eq(&self, other: &Self) -> bool {
        self.solucion == other.solucion && self.karma == other.karma
    }
}

impl Souls {
    pub fn new( n_var : usize, formula: Vec<i64>, rng : StdRng, k : usize, edad_maximo: f64, id: usize) -> Self {

        Souls {
            formula,
            solucion: vec![0; n_var],
            karma: 0.0,
            k,
            rng,
            n_var,
            karma_anterior: 0.0,
            mismo_karma: 0,
            edad_maximo,
            id,
        }
    }

    pub fn aleatorizar_solucion(&mut self) {
        for i in 1..self.solucion.len() {
            self.cambiar_valor_aleatorio(i);
        }
    }

    pub fn influenciar(&mut self, guia: Souls, anio: f64) {
        let diferencias : Vec<usize> = (0..self.n_var).filter(|&i| self.solucion[i] != guia.solucion[i]).collect();

        if diferencias.is_empty() {
            return;
        }
        let i = diferencias[self.rng.random_range(0..diferencias.len())];
        let valor = self.rng.random_range(0.0..1.0);
        if valor >= ((anio+2.0) / self.edad_maximo) {
            self.solucion[i] = guia.solucion[i];
            self.karma = self.fitness();
        } else {
            let valor_original = self.solucion[i];
            self.solucion[i] = guia.solucion[i];
            let nuevo_fitness = self.fitness();
            if nuevo_fitness < self.karma {
                self.karma = nuevo_fitness;
            } else {
                self.solucion[i] = valor_original;
            }
        }
    }

    pub fn barrido(&mut self) {
        println!("Entramos barrido");
        for i in 0..self.solucion.len(){
            if self.solucion[i] == 1 {
                self.cambiar_valor(i);
                let fit = self.fitness();
                if fit < self.karma {
                    self.karma = fit;
                } else {
                    self.cambiar_valor(i);
                } 
            }
        }
        println!("Barrido: {}", self.karma);
    }

    pub fn autodidacta(&mut self, anio: f64) {
    
        let mut clausulas_rotas = Vec::new();
        let mut i = 0;
        while i < self.formula.len() {
            let v1 = self.evaluar_variable(i);
            let v2 = self.evaluar_variable(i+1);
            let v3 = self.evaluar_variable(i+2);
            
            if (v1 + v2 + v3) == 0 {
                clausulas_rotas.push(i); 
            }
            i += 3;
        }

        if clausulas_rotas.is_empty() {
            let positivos : Vec<usize> = (0..self.n_var).filter(|&i| self.solucion[i] == 1).collect();
            let id = positivos[self.rng.random_range(0..positivos.len())];
            self.cambiar_valor(id);
            let nuevo_karma = self.fitness();
            if nuevo_karma < self.karma {
                self.karma = nuevo_karma;
            } else {
                self.cambiar_valor(id);
            }
            return;
        }

        let clausula_id = clausulas_rotas[self.rng.random_range(0..clausulas_rotas.len())];

        let variable_id = self.rng.random_range(0..3);
        let literal = self.formula[clausula_id + variable_id];
        let variable_a_cambiar = literal.abs() as usize; 
        self.cambiar_valor(variable_a_cambiar);
        let nuevo_karma = self.fitness();

        if nuevo_karma <= self.karma {
            self.karma = nuevo_karma;
        } else {
            let probabilidad = (anio + 5.0) / self.edad_maximo; 
            let random_val = self.rng.random_range(0.0..1.0);
            if random_val > probabilidad { 
                 self.karma = nuevo_karma;
            } else {
                self.cambiar_valor(variable_a_cambiar); // Revertir
            }
        }
    }
    
    pub fn cambiar_valor_aleatorio(&mut self, i : usize) {
        self.solucion[i] = if self.rng.gen_range(0.0..1.0) < 0.5 {
            0
        } else {
            1
        };
    }

    pub fn cambiar_valor(&mut self, i : usize) {
        self.solucion[i] = if self.solucion[i] == 0 {
            1
        } else {
            0
        };
    }

    

    pub fn fitness(&self) -> f64 {
        let mut i = 0;
        let mut clausulas = 0;
        while i < self.formula.len() {
            let v1 = self.evaluar_variable(i);
            let v2 = self.evaluar_variable(i+1);
            let v3 = self.evaluar_variable(i+2);

            clausulas = if (v1+v2+v3) > 0 {
                clausulas + 1
            } else {
                clausulas
            };
            i = i + 3;
        }

        let mut positivas = 0;
        for i in self.solucion.iter() {
            positivas = if *i > 0 {
                positivas + 1
            } else {
                positivas
            }
        }

        let castigo_clausula = (self.n_var as f64).powi(2);
        let costo_variable = 1.0;
        let clausulas_fallidas = (self.k - clausulas) as f64;
        
        let f = ((clausulas_fallidas * castigo_clausula) + (positivas as f64 * costo_variable)) / (self.n_var) as f64;
        return f; 
    }

    fn evaluar_variable(&self, i : usize) -> u32 {
        if self.formula[i] > 0 {
            return self.solucion[self.formula[i] as usize];
        } else {
            if self.solucion[self.formula[i].abs() as usize] == 0 {
                return 1;
            }else {
                return 0;
            }
        }
    }
}
