use std::fs::OpenOptions;
use std::io::Write;
use std::io;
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
    pub nirvana: Vec<Souls>,
    k : usize,
    semilla : u64,
    formula: Vec<i64>,
    comunidad: Vec<Community>,
    rng: StdRng,
    muertos: Vec<Souls>,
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
            muertos: Vec::new(),
        }
    }

    pub fn iniciar(&mut self, n: usize, max_life_time: usize, souls_size: usize, communities_size: usize, nombre_archivo : String) {
        let mut souls: Vec<Souls> = self.generar_souls(souls_size, max_life_time as f64);
        self.actualizar_best_guru(&souls);
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(format!("Resultados/{}_s{}_n{}_max{}_ssize{}_csize{}.txt", nombre_archivo, self.semilla, n, max_life_time, souls_size, communities_size )).expect("Fallo al abrir archivo");
        
        for g in 0..n {
            println!("--- Generación {} ---", g);
            let mut poblacion: Humans = self.generar_poblacion(communities_size, souls);
            self.ejecutar_generacion(&mut poblacion, max_life_time);
            souls = self.recolectar_almas(poblacion);
//            self.evaluar_nirvana(&mut souls);
            self.actualizar_best_guru(&souls);
            if let Some(bg) = &self.best_guru {
                println!("Mejor Fitness Global: {}", bg.karma);
            }

            for alma in souls.iter() {
                let nombre = format!("A:{} G:{} fit:{}\n", alma.id, g, alma.karma);
                file.write_all(nombre.as_bytes()).expect("Fallo al escribir");
            }
        }
        
        let mut g_new = self.best_guru.clone().unwrap();
        g_new.barrido();
        let mut r : u64 = 0;
        for i in 1..g_new.solucion.len() {
            if g_new.solucion[i] == 1 {
                r = r | (1 << i);
            }
        }
        let mejor = format!("MSol: {:?}\nMFit: {}\nnum: {:x}\n", g_new.solucion, g_new.karma, r);
        file.write_all(mejor.as_bytes()).expect("Fallo archivo");
        self.best_guru = Some(g_new);
        
    }

    fn evaluar_nirvana(&mut self, souls: &mut Vec<Souls>) {
        for i in (0..souls.len()).rev() {
            let s = &mut souls[i];
            if s.karma_anterior == s.karma {
                s.mismo_karma = s.mismo_karma + 1;
                if s.mismo_karma > 8 {
                    let removida = souls.swap_remove(i);
                    self.nirvana.push(removida);
                }
            } else {
                s.karma_anterior = s.karma;
                s.mismo_karma = 0;
            }
        }
    }
    
    fn recolectar_almas(&mut self, poblacion: Humans) -> Vec<Souls> {
        let mut todas = Vec::new();
        todas.extend(poblacion.ateos);
        for comunidad in &mut self.comunidad {
            todas.extend(comunidad.communers.clone());
 /*           if comunidad.guru.karma == comunidad.guru.karma_anterior {
                comunidad.guru.mismo_karma += 1;
                if comunidad.guru.mismo_karma > 10 {
                    self.nirvana.push(comunidad.guru.clone());
                }else {
                    todas.push(comunidad.guru.clone());
                }
                
            } else {*/
                comunidad.guru.karma_anterior = comunidad.guru.karma;
                comunidad.guru.mismo_karma = 0;
                todas.push(comunidad.guru.clone());
            //}

        }
        todas.append(&mut self.muertos);
        todas
    }

    fn actualizar_best_guru(&mut self, poblacion: &Vec<Souls>) {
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
        for i in 0..max_life_time {
            self.perform_guru(i as f64);
            self.perform_atheist(&mut poblacion.ateos, i as f64);
            self.perform_commoner(i as f64);
            self.random_death(poblacion);
            for grupo in self.comunidad.iter_mut() {
                match &self.best_guru {
                    None => self.best_guru = Some(grupo.guru.clone()),
                    Some(actual) => {
                        if grupo.guru.karma < actual.karma {
                            self.best_guru = Some(grupo.guru.clone());
                        }
                    }
                }
            }
        }
    }

    fn perform_guru(&mut self, anio: f64){
        for c in self.comunidad.iter_mut() {
            let guru = &mut c.guru;
            if let Some(bg) = &self.best_guru {
                guru.influenciar(bg.clone(), anio);
            }
            guru.autodidacta(anio);
            guru.karma = guru.fitness();
        }
    }

    fn perform_commoner(&mut self, anio: f64) {
        for grupo in self.comunidad.iter_mut() {
            let mut nuevo_guru_indice : i64 = -1;
            let mut nuevo_guru_karma : f64 = grupo.guru.karma;
            for i in 0..grupo.communers.len() {
                // Influencia por el guru del grupo
                grupo.communers[i].influenciar(grupo.guru.clone(), anio);
                // Influencia por el mejor guru
                if let Some(bg) = &self.best_guru {
                    grupo.communers[i].influenciar(bg.clone(), anio);
                }
                // Influencia del vecino
                let vecino = if i == 0 {
                    grupo.communers[grupo.communers.len()-1].clone()
                } else {
                    grupo.communers[i-1].clone()
                };
                grupo.communers[i].influenciar(vecino, anio);

                grupo.communers[i].karma = grupo.communers[i].fitness();
                if grupo.communers[i].karma < nuevo_guru_karma {
                    nuevo_guru_karma = grupo.communers[i].karma;
                    nuevo_guru_indice = i as i64;
                }
            }

            if nuevo_guru_indice != -1 {
                let aux = grupo.guru.clone();
                grupo.guru =  grupo.communers[nuevo_guru_indice as usize].clone();
                grupo.communers[nuevo_guru_indice as usize] = aux;
            }
        }
    }

    fn perform_atheist(&mut self, atheist:&mut Vec<Souls>, anio: f64) {
        for i in 0..atheist.len()  {
            atheist[i].autodidacta(anio);
            atheist[i].karma = atheist[i].fitness();
        }
    }

    fn random_death(&mut self, poblacion: &mut Humans) {
        let p = self.rng.random_range(0.0..1.0);
        if p < 0.33 {
            if !poblacion.gurus.is_empty() {
                let idx = self.rng.random_range(0..self.comunidad.len());
                let comunidad = &mut self.comunidad[idx];

                if !comunidad.communers.is_empty() {
                    let ng_i = Self::get_guru_index(&comunidad.communers);
                    let ng = comunidad.communers.swap_remove(ng_i);
                    let viejo_guru = comunidad.guru.clone();
                    comunidad.guru = ng;
                    self.muertos.push(viejo_guru);
                }
            }
        } else if p < 0.66 {
            if self.comunidad.len() > 0 {
                let id_c = self.rng.random_range(0..self.comunidad.len());
                let comunidad = &mut self.comunidad[id_c];
                if !comunidad.communers.is_empty() {
                    let id_communer = self.rng.random_range(0..comunidad.communers.len());
                    let muerto = comunidad.communers.swap_remove(id_communer);
                    self.muertos.push(muerto);
                }
            }
        } else {
            if !poblacion.ateos.is_empty() {
                let idx = self.rng.random_range(0..poblacion.ateos.len());
                let at = poblacion.ateos.swap_remove(idx);
                self.muertos.push(at);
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
    
    fn generar_souls(&mut self, souls_size : usize, max_life_time: f64) -> Vec<Souls>{
        let mut almas : Vec<Souls> = Vec::new();
        for i in 0..souls_size {
            let nueva_semilla : u64 = self.rng.random();
            let nuevo_rgn = StdRng::seed_from_u64(nueva_semilla);
            
            let mut alma = Souls::new(self.n_var, self.formula.clone(), nuevo_rgn, self.k, max_life_time, i);
            alma.aleatorizar_solucion();
            alma.karma = alma.fitness();
            almas.push(alma);
        }
        return almas;
    }

    
    fn generar_poblacion(&mut self, communities_size: usize, mut souls: Vec<Souls>) -> Humans {
        self.comunidad.clear();
        let min_ateos = souls.len()/5;
        let max_ateos = souls.len()/3;
        
        let at_size = if min_ateos < max_ateos {
            self.rng.gen_range(souls.len()/5..souls.len()/3)
        } else {
            min_ateos
        };
        //println!("at: {}", at_size);
        //let at_size = self.rng.gen_range(10..50); 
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
