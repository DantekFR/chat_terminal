use std::collections::HashMap;



pub struct Stats {
    total: u32,
    par_pseudo: HashMap<String, u16>,
}

impl Stats {
    pub fn nouvelles() -> Self {
        Stats { total: 0, par_pseudo: HashMap::new() }
    }
    pub fn compter(&mut self, pseudo: &str) {
        self.total += 1;

        *self.par_pseudo.entry(pseudo.to_string()).or_insert(0) +=1;
    }
}