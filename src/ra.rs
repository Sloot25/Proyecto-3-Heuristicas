use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

use crate::Souls;


pub struct Humans {
    gurus: Vec<Souls>,
    communers: Vec<Souls>,
    ateos: Vec<Souls>,
    animals: Vec<Souls>,
}

pub struct Community {
    guru: Souls,
    communers: Vec<Souls>,
}

pub struct Ra{
    nirvana: Vec<Souls>,
    k : usize,
    semilla : u64,
    formula: Vec<i64>,
    comunidad: Vec<Community>,
    rng: StdRng,
    pub best_guru : Option<Souls>,
    n_var: usize,
}

impl Ra {
    pub fn new(k : usize, formula: Vec<i64>, semilla: u64, n_var : usize) -> Self {
        let mut rng = StdRng::seed_from_u64(semilla); 
        Ra {
            best_guru: None,
            nirvana: Vec::new(),
            comunidad: Vec::new(),
            semilla,
            formula,
            k,
            rng,
            n_var,
        }
    }

    pub fn iniciar(&mut self, n: usize, max_life_time: usize, souls_size: usize, communities_size: usize) {
        let mut souls: Vec<Souls> = self.generar_souls(souls_size);
        self.actualizar_best_guru(&souls);
        for g in 0..n {
            println!("--- Generación {} ---", g);
            let mut poblacion: Humans = self.generar_poblacion(communities_size, souls);
            self.ejecutar_generacion(&mut poblacion, max_life_time);
            souls = self.recolectar_almas(poblacion);
            self.actualizar_best_guru(&souls);
            if let Some(bg) = &self.best_guru {
                println!("Mejor Fitness Global: {}", bg.karma);
            }
        }
    }

    fn recolectar_almas(&self, poblacion: Humans) -> Vec<Souls> {
        let mut todas = Vec::new();
        todas.extend(poblacion.gurus);
        todas.extend(poblacion.ateos);
        for comunidad in &self.comunidad {
            todas.extend(comunidad.communers.clone());
        }
        todas
    }

    fn actualizar_best_guru(&mut self, poblacion: &Vec<Souls>) {
/*        for g in &poblacion.gurus {
            match &self.best_guru {
                None => self.best_guru = Some(g.clone()),
                Some(actual) => {
                    if g.karma < actual.karma {
                        self.best_guru = Some(g.clone());
                    }
                }
            }
    }*/
        for s in poblacion {
            match &self.best_guru {
                None => self.best_guru = Some(s.clone()),
                Some(actual) => {
                    if s.karma < actual.karma {
                        self.best_guru = Some(s.clone());
                    }
                }
            }
        }
    }

    fn ejecutar_generacion(&mut self, poblacion: &mut Humans, max_life_time : usize) {
        for _ in 0..max_life_time {
            self.perform_guru(&mut poblacion.gurus);
            self.perform_atheist(&mut poblacion.ateos);
            self.perform_commoner();
            self.random_death(poblacion);
        }
    }

    fn perform_guru(&mut self, gurus : &mut Vec<Souls>){
        for guru in gurus.iter_mut() {
            if let Some(bg) = &self.best_guru {
                guru.influenciar(bg.clone());
            }
            guru.autodidacta();
            guru.karma = guru.fitness();
        }
    }

    fn perform_commoner(&mut self) {
        for grupo in self.comunidad.iter_mut() {
            for i in 0..grupo.communers.len() {
                // Influencia por el guru del grupo
                grupo.communers[i].influenciar(grupo.guru.clone());
                // Influencia por el mejor guru
                if let Some(bg) = &self.best_guru {
                    grupo.communers[i].influenciar(bg.clone());
                }
                // Influencia del vecino
                let vecino = if i == 0 {
                    grupo.communers[grupo.communers.len()-1].clone()
                } else {
                    grupo.communers[i-1].clone()
                };
                grupo.communers[i].influenciar(vecino);

                grupo.communers[i].karma = grupo.communers[i].fitness();
            }
        }
    }

    fn perform_atheist(&mut self, atheist:&mut Vec<Souls>) {
        for a in atheist.iter_mut() {
            a.autodidacta();
            a.karma = a.fitness();
        }
    }

    fn random_death(&mut self, poblacion: &mut Humans) {
        let p = self.rng.gen_range(0.0..1.0);
        if p < 0.33 {
            if !poblacion.gurus.is_empty() {
                let idx = self.rng.gen_range(0..poblacion.gurus.len());
                let guru_muerto = poblacion.gurus.swap_remove(idx);
                
                for c in self.comunidad.iter_mut() {
                    if guru_muerto == c.guru {
                    if c.communers.is_empty() {
                        break;
                    }
                        let ng_i = Self::get_guru_index(&c.communers);
                        let ng = c.communers.swap_remove(ng_i);
                        if let Some(idx_global) = poblacion.communers.iter().position(|x| *x == ng) {
                            poblacion.communers.swap_remove(idx_global);
                        }
                        poblacion.gurus.push(ng.clone());
                        c.guru = ng;
                        break;
                    }
                }
            }
        } else if p < 0.66 {
            if !poblacion.communers.is_empty() {
                let idx = self.rng.gen_range(0..poblacion.communers.len());
                let communer = poblacion.communers.swap_remove(idx);
                for c in self.comunidad.iter_mut() {
                    if let Some(idx_local) = c.communers.iter().position(|x| *x == communer) {
                        c.communers.swap_remove(idx_local);
                        break;
                    }
                }
            }
        } else {
            if !poblacion.ateos.is_empty() {
                let idx = self.rng.gen_range(0..poblacion.ateos.len());
                let _ = poblacion.ateos.swap_remove(idx);
            }
        }
    }
    
    fn get_guru_index(communers: &Vec<Souls>) -> usize {
        let mut best_index = 0;
        for (i, c) in communers.iter().enumerate() {
            if c.karma < communers[best_index].karma {
                best_index = i;
            }
        }
        return best_index;
    }
    
    fn generar_souls(&mut self, souls_size : usize) -> Vec<Souls>{
        let mut almas : Vec<Souls> = Vec::new();
        for _ in 0..souls_size {
            let nueva_semilla : u64 = self.rng.random();
            let nuevo_rgn = StdRng::seed_from_u64(nueva_semilla);
            
            let mut alma = Souls::new(self.n_var, self.formula.clone(), nuevo_rgn, self.k);
            alma.aleatorizar_solucion();
            alma.karma = alma.fitness();
            almas.push(alma);
        }
        return almas;
    }

    
    fn generar_poblacion(&mut self, communities_size: usize, mut souls: Vec<Souls>) -> Humans {
        self.comunidad.clear();
        let at_size = self.rng.gen_range(10..50); 
        let mut ateos = Vec::with_capacity(at_size);
        for _ in 0..at_size {
            if !souls.is_empty() {
                let idx = self.rng.gen_range(0..souls.len());
                ateos.push(souls.swap_remove(idx));
            }
        }
        souls.sort_by(|a, b| a.karma.partial_cmp(&b.karma).unwrap());
        let count_gurus = std::cmp::min(communities_size, souls.len());
        let gurus: Vec<Souls> = souls.drain(0..count_gurus).collect();
        let total_restante = souls.len();
        let base_count = if communities_size > 0 { total_restante / communities_size } else { 0 };
        let remainder = if communities_size > 0 { total_restante % communities_size } else { 0 };
        let mut global_communers = Vec::new();
        for i in 0..communities_size {
            let count = base_count + if i < remainder { 1 } else { 0 };
            use rand::seq::SliceRandom;
            souls.shuffle(&mut self.rng); 
            let mut local_communers = if count > 0 && souls.len() >= count {
                souls.split_off(souls.len() - count)
            } else {
                Vec::new()
            };
            for c in local_communers.iter() {
                global_communers.push(c.clone());
            }
            if i < gurus.len() {
                let comunidad = Community {
                    guru: gurus[i].clone(),
                    communers: local_communers,
                };
                self.comunidad.push(comunidad);
            }
        }
        
        Humans {
            gurus,
            communers: global_communers,
            ateos,
            animals: Vec::new(),
        }
    }
    
}
