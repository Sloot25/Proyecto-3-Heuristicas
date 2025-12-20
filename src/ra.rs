use std::fs::OpenOptions;
use std::io::Write;
use std::cmp::Ordering;
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;
use rand::seq::SliceRandom;

use crate::Souls;
/// Estructura correspondiente a los componentes de una población
pub struct Humans {
    gurus: Vec<Souls>,
    communers: Vec<Souls>,
    ateos: Vec<Souls>,
}
/// Estructura correspondiente a los componentes de una comunidad
pub struct Community {
    guru: Souls,
    communers: Vec<Souls>,
}

/// Estructura correspondiente a RA
///
/// Se encarga de almacenar las comunidades, el nirvana, los animales y los muertos
/// De la misma manera se encarga de almacenas al mejor guru, el fitness anterior y el
/// contador de estancamiento. Finalmente almacena los valores que son de utilidad para los algoritmos.
///
pub struct Ra {
    pub nirvana: Vec<Souls>,
    pub animals_queue: Vec<(Souls, usize)>, 
    k: usize,
    semilla: u64,
    formula: Vec<i64>,
    comunidad: Vec<Community>,
    rng: StdRng,
    muertos: Vec<Souls>,
    pub best_guru: Option<Souls>,
    n_var: usize,
    fitness_historico: f64,
    contador_estancamiento: usize,
}

impl Ra {
    /// Recibe el numero de clausulas, la formula, la semilla y el numero de variables 
    pub fn new(k: usize, formula: Vec<i64>, semilla: u64, n_var: usize) -> Self {
        let rng = StdRng::seed_from_u64(semilla); 
        Ra {
            best_guru: None,
            nirvana: Vec::new(),
            animals_queue: Vec::new(),
            comunidad: Vec::new(),
            semilla,
            formula,
            k,
            rng,
            n_var,
            muertos: Vec::new(),
            fitness_historico: f64::MAX,
            contador_estancamiento: 0,
        }
    }

    /// Función encargada de ejecutar el algoritmo de RA
    ///
    /// Recibe como parametros lo siguiente:
    /// - n: usize: Numero de generaciones
    /// - max_life_time:usize : Maximo tiempo de vida de cada generación
    /// - souls_size:usize: Tamaño de las almas.
    /// - communities_size:usize : Tamaño de las comunidades
    /// - nombre_archivo:String : Nombre del archivo a generar.
    ///
    /// La función se encarga de generar las  almas, escoger el mejor guru y empezar las iteraciones por
    /// generacion, por lo que cada iteración de la generación se encarga de sacar los animales de su confinamiento
    /// ordenar los karma, generar las poblaciones y ejecutar cada uno de los procesos de cada generación mientras se
    /// mantenga el tiempo de vida. Posteriormente recolecta las almas de la poblacion, adquiere las almas que se encuentran
    /// en el nirvana, mientras que de la misma forma toma a aquellos que serán castigados convirtiendolos en animales. 
    /// Finalmente se encarga de gestionar si ocurrio un estancamiento de las soluciones.
    ///
    /// Una vez terminada la ejecución, hace barrido en los valores que se encuentran en el nirvana y escribe la mejor solución en el archivo correspondiente
    ///
    pub fn iniciar(&mut self, n: usize, max_life_time: usize, souls_size: usize, communities_size: usize, nombre_archivo: String) {
        let mut souls: Vec<Souls> = self.generar_souls(souls_size, max_life_time as f64);
        for s in &mut souls {
            s.karma = s.fitness();
        }
        self.actualizar_best_guru(&souls);
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(format!("Resultados/{}_s{}_n{}_max{}_ssize{}_csize{}.txt", nombre_archivo, self.semilla, n, max_life_time, souls_size, communities_size ))
            .expect("Fallo al abrir archivo");

        for g in 0..n {
            println!("--- Generación {} ---", g);
            let mut ex_animales = self.liberar_animales();
            souls.append(&mut ex_animales);
            self.ordenar_por_karma(&mut souls);
            let mut poblacion: Humans = self.generar_poblacion(communities_size, souls);
            self.ejecutar_generacion(&mut poblacion, max_life_time);
            souls = self.recolectar_almas(poblacion);
            self.ordenar_por_karma(&mut souls);
            self.actualizar_best_guru(&souls);
            if let Some(bg) = &self.best_guru {
                println!("Mejor Fitness Global: {}", bg.karma);
            }
            for alma in souls.iter() {
                let nombre = format!("A:{} G:{} fit:{}\n", alma.id, g, alma.karma);
                file.write_all(nombre.as_bytes()).expect("Fallo al escribir");
            }
            let (almas_nirvana, resto): (Vec<Souls>, Vec<Souls>) = souls.into_iter()
                .partition(|s| s.karma < 1.0); 
            
            self.nirvana.extend(almas_nirvana);
            souls = resto;
            if souls.len() > communities_size {
                let num_castigados = (souls.len() / 10) as usize; 
                if num_castigados > 0 {
                    let nuevos_animales: Vec<Souls> = souls.split_off(souls.len() - num_castigados);
                    for alma in nuevos_animales {
                        self.animals_queue.push((alma, 3));
                    }
                }
            }

            self.gestionar_estancamiento(&mut souls);
            if souls.len() < communities_size {
                let nuevos = self.generar_souls(souls_size - souls.len(), max_life_time as f64);
                souls.extend(nuevos);
            }
        }

        for s in &mut self.nirvana {
            s.barrido();
            if let Some(bg) = &self.best_guru {
                if bg.karma > s.karma {
                    self.best_guru = Some(s.clone());
                }
            }
        }
        
        if let Some(bg) = &self.best_guru {
            let mut g_new = bg.clone();
            g_new.barrido();
            let mut r : u64 = 0;
            for i in 1..std::cmp::min(g_new.solucion.len(), 64) {
                if g_new.solucion[i] == 1 {
                    r = r | (1 << i);
                }
            }
            let mejor = format!("MSol: {:?}\nMFit: {}\nnum: {:x}\n", g_new.solucion, g_new.karma, r);
            file.write_all(mejor.as_bytes()).expect("Fallo archivo");
            self.best_guru = Some(g_new);
        }
    }


    fn ordenar_por_karma(&self, souls: &mut Vec<Souls>) {
        souls.sort_by(|a, b| a.karma.partial_cmp(&b.karma).unwrap_or(Ordering::Equal));
    }

    fn liberar_animales(&mut self) -> Vec<Souls> {
        let mut liberados = Vec::new();
        let mut siguen_presos = Vec::new();
        for (mut alma, tiempo) in self.animals_queue.drain(..) {
            if tiempo <= 1 {
                alma.aleatorizar_solucion();
                alma.karma = alma.fitness();
                liberados.push(alma);
            } else {
                siguen_presos.push((alma, tiempo - 1));
            }
        }
        self.animals_queue = siguen_presos;
        liberados
    }

    /// Función encargada de gestionar el estancamiento
    ///
    /// Si el fitness del mejor guru es mejor que el actual reinicia el contador y prosigue, en otro caso aumenta
    /// el contador en uno, una vez que llegamos al estancamiento a la mitad de las almas será realizado el valor contrario
    /// de la solución convirtiendo sus 0ros en 1nos y sus 1nos en 0ros.
    ///
    /// Recibe como parametro el vector de almas ordenado de manera ascendente.
    ///
    fn gestionar_estancamiento(&mut self, souls: &mut Vec<Souls>) {
        let mejor_actual = self.best_guru.as_ref().map(|g| g.karma).unwrap_or(f64::MAX);
        if mejor_actual < self.fitness_historico {
            self.fitness_historico = mejor_actual;
            self.contador_estancamiento = 0;
        } else {
            self.contador_estancamiento += 1;
        }
        if self.contador_estancamiento >= 20 {
            if let Some(lider) = &self.best_guru {
                let mitad = souls.len() / 2;
                for i in mitad..souls.len() {
                    for j in 1..souls[i].solucion.len() {
                        souls[i].solucion[j] = 1 - lider.solucion[j];
                    }
                    souls[i].karma = souls[i].fitness();
                }
            }
            self.contador_estancamiento = 0;
        }
    }

    /// Función encargada de recolectar las almas de la población.
    /// Para ello itera sobre cada una de las almas, para despues recopilarlas para regresarlas
    /// como el nuevo vector de almas.
    ///
    /// Parametro
    /// - poblacion:Humans : Se encarga de proporcionar las poblaciones
    ///
    /// Regresa la recopilación de las almas.
    fn recolectar_almas(&mut self, mut poblacion: Humans) -> Vec<Souls> {
        let mut todas = Vec::new();
        todas.append(&mut poblacion.ateos);
        
        for comunidad in &mut self.comunidad {
            todas.push(comunidad.guru.clone());
            todas.append(&mut comunidad.communers);
        }
        
        todas.append(&mut self.muertos);
        todas
    }

    /// Función encargada de actualizar el mejor guru.
    ///
    /// Parametro:
    /// - poblacion: &Vec<Souls> : Las almas de la cual tomar el nuevo guru.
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

    /// Función encargada de ejecutar los algoritmos dependiendo de cada individuo para su aproximación a la solución
    /// En caso de que algún guru mejore la solución general se selecciona un nuevo mejor guru
    ///
    /// Parametros: 
    /// - poblacion:&mut Humans : Poblacion de las personas
    /// - max_life_time:usize : vida maxima que puede tener una generación
    ///
    fn ejecutar_generacion(&mut self, poblacion: &mut Humans, max_life_time : usize) {
        for i in 0..max_life_time {
            let anio = i as f64;
            self.perform_guru(anio);
            self.perform_atheist(&mut poblacion.ateos, anio);
            self.perform_commoner(anio);
            self.random_death(poblacion);
            for grupo in self.comunidad.iter_mut() {
                if let Some(bg) = &self.best_guru {
                    if grupo.guru.karma < bg.karma {
                        self.best_guru = Some(grupo.guru.clone());
                    }
                }
            }
        }
    }

    /// Función encargada de las acciones de un guru
    ///
    /// Se encarga de iterar sobre cada uno de los miembros de la comunidad, cada guru se
    /// influencia del mejor guru y se encarga de ser autodidacta para finalmente actualizar su karma
    ///
    /// Parametros:
    /// - anio: Edad actual de la poblacion.
    ///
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

    /// Función encargada de las acciones de una persona común.
    ///
    /// La función se encarga de iterar sobre cada una de las comunidades y en cada comunidad
    /// va a iterar sobre cada uno de los inviduos, los cuales se encargan de verse influenciados
    /// por el mejor guru, el guru de su comunidad y el vecino de la izquierda en el vector de communers.
    /// Una vez terminado, si alguna persona es mejor que el guru de la comunidad se intercambian.
    ///
    /// Parametros:
    /// - anio: Edad actual de la población.
    fn perform_commoner(&mut self, anio: f64) {
        for grupo in self.comunidad.iter_mut() {
            let mut nuevo_guru_indice : i64 = -1;
            let mut nuevo_guru_karma : f64 = grupo.guru.karma;
            
            for i in 0..grupo.communers.len() {
                grupo.communers[i].influenciar(grupo.guru.clone(), anio);
                if let Some(bg) = &self.best_guru {
                    grupo.communers[i].influenciar(bg.clone(), anio);
                }
                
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
                grupo.guru = grupo.communers[nuevo_guru_indice as usize].clone();
                grupo.communers[nuevo_guru_indice as usize] = aux;
            }
        }
    }

    /// Función encargada de las acciones de una persona ateista.
    ///
    /// Cada ateo se encarga de hacer una busqueda autodidacta
    ///
    /// Parametros:
    /// - anio: Edad actual de la población.
    fn perform_atheist(&mut self, atheist:&mut Vec<Souls>, anio: f64) {
        for i in 0..atheist.len()  {
            atheist[i].autodidacta(anio);
            atheist[i].karma = atheist[i].fitness();
        }
    }

    /// Función encargada de realizar una muerte aleatoria.
    ///
    /// La función se encarga de realizar la muerte aleatoria de un miembro de la población. Dada una
    /// probabilidad se encarga de elegir un valor aleatorio sobre el cual seleccionara si eliminar a un guru
    /// a una persona comun o a un ateista.
    ///
    /// Parametros:
    /// - poblacion: &mut Humans: población de la cual tomar un individuo.
    ///
    fn random_death(&mut self, poblacion: &mut Humans) {
        let p = self.rng.random_range(0.0..1.0);
        if p < 0.2 {
            if !self.comunidad.is_empty() {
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
        } else if p < 0.4 { 
            if self.comunidad.len() > 0 {
                let id_c = self.rng.random_range(0..self.comunidad.len());
                let comunidad = &mut self.comunidad[id_c];
                if !comunidad.communers.is_empty() {
                    let id_communer = self.rng.random_range(0..comunidad.communers.len());
                    let muerto = comunidad.communers.swap_remove(id_communer);
                    self.muertos.push(muerto);
                }
            }
        } else if p < 0.5 { 
            if !poblacion.ateos.is_empty() {
                let idx = self.rng.random_range(0..poblacion.ateos.len());
                let at = poblacion.ateos.swap_remove(idx);
                self.muertos.push(at);
            }
        }
    }

    /// Función encargada de obtener el indice de un guru.
    ///
    /// Función encargada de obtener el indice del mejor individuo entre un vector de almas.
    fn get_guru_index(communers: &Vec<Souls>) -> usize {
        let mut best_index = 0;
        for (i, c) in communers.iter().enumerate() {
            if c.karma < communers[best_index].karma {
                best_index = i;
            }
        }
        return best_index;
    }


    /// Función encargada de generar un conjunto de almas dada el tamaño de las almas y el tiempo maximo de vida de una generación
    ///
    /// Parametros:
    /// - souls_size: usize: Tamaño de las almas
    /// - max_life_time: f64: Tiempo maximo de vida.
    ///
    /// La función  se encarga de generar una nueva semilla de manera aleatoria, para después con él generar un nuevo generador
    /// de numeros aleatorios y finalmente una nueva alma, aleatorizar la solución y calcular su karma.
    ///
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

    /// Función encargada de generar una población dado el tamaño de una comunidad y las almas a clasificar
    ///
    /// La función se encarga de limpiar la comunidad, generar los nuevos gurus, despues aleatoriamente
    /// toma un numero de ateos entre el rango de ateos a generar. Una vez realizado esto divide las almas restantes
    /// entre distintas comunidades hasta que no queden almas.
    /// Finalmente regresa la estructura de la poblacion.
    ///
    /// Parametros:
    /// - communities_size: usize: Tamaño de la comunidad
    /// - souls: Vec<Souls>: Almas a clasificar
    ///
    /// Regresa
    /// Estructura de poblacion Humans con las almas clasificadas.
    fn generar_poblacion(&mut self, communities_size: usize, mut souls: Vec<Souls>) -> Humans {

        self.comunidad.clear();
        let count_gurus = std::cmp::min(communities_size, souls.len());
        let gurus: Vec<Souls> = souls.drain(0..count_gurus).collect();
        souls.shuffle(&mut self.rng);
        let min_ateos = std::cmp::max(1, souls.len() / 8);
        let max_ateos = std::cmp::max(2, souls.len() / 4);
        let at_size = self.rng.random_range(min_ateos..=max_ateos);
        let mut ateos = Vec::new();

        if !souls.is_empty() {
            let take = std::cmp::min(at_size, souls.len());
            ateos = souls.drain(0..take).collect();
        }

        let mut global_communers = Vec::new();
        let total_restante = souls.len();

        let base_count = if communities_size > 0 {
            total_restante / communities_size
        } else {
            0
        };
        
        let remainder = if communities_size > 0 {
            total_restante % communities_size
        } else {
            0
        };

        for i in 0..communities_size {
            let count = base_count + if i < remainder { 1 } else { 0 };
            
            let mut local_communers = Vec::new();
            if count > 0 && !souls.is_empty() {
                let take = std::cmp::min(count, souls.len());
                local_communers = souls.drain(0..take).collect();
            }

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
        }
    }
}
