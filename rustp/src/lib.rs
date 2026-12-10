
use pyo3::types::tuple;
use rand::RngExt;
use rand::rngs::SmallRng;
use pyo3::prelude::*;
use pyo3::wrap_pyfunction;
mod score_module;
mod network;
use network::NeuronNetwork;
use crate::score_module::ScoreSystem;

#[pyclass]
struct Unit{
    cart : Cart,
    pole : Pole,
    score: ScoreSystem,
    nn : NeuronNetwork,
   
}

impl Pole {
    fn new()-> Self{
        Self 
        {
            world: World::new(),
            ax: 0.0,
            ay: 0.0,
            x1: 0.0,
            y1: 0.0,
            angle: 0.0,
            weight_mass: 0.0,
            length: 0.0,
            angle_velocity: 0.0,
            alpha_angle: 0.0,
            radians_normal: 0.0
        }
    }
    fn set_default(&mut self , cart : &Cart){
        self.ax = cart.polex;
        self.ay = cart.poley;

        

        self.weight_mass    =      5.0;

        self.length         =  145.0;

        self.angle          =  5.0_f64.to_radians();
        self.angle_velocity =    0.0;
        self.alpha_angle    =    0.0;
        self.endofpole();

    }

    // Normalizing values
    fn normalize_values(&mut self){
        self.radians_normal = ((self.angle + std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI)-std::f64::consts::PI)/std::f64::consts::PI;
    }

    // Calculation endpole x , y
    fn endofpole (&mut self){
        self.x1 = self.ax + self.length * self.angle.sin();
        self.y1 = self.ay - self.length * self.angle.cos();
        
    }
    
    // Calculating phisics of pole
    fn calculate_phisics(&mut self , cart : &Cart){
        self.ax = cart.polex;
        self.alpha_angle = (self.world.gravity * self.angle.sin() - cart.a*self.angle.cos())/self.length;
        self.angle_velocity = self.angle_velocity + self.alpha_angle * self.world.delta_t;
        self.angle = self.angle + self.angle_velocity * self.world.delta_t;
        self.endofpole();
    }
}

impl Unit{
    fn new() -> Self {
        Self { 
               score:ScoreSystem::new(),
               nn:NeuronNetwork::new(),

            }
    }
    fn step(&mut self){


        self.nn.get_variables(self.cart.cartx, self.cart.velocity, self.pole.angle, self.pole.angle_velocity);

        self.score.check_situation(&mut self.cart, &mut self.pole);
        self.score.calculate_score();

        
    }
}

#[pyclass]
struct Simulation{
    units : Vec<Unit>,

}

#[pymethods]
impl Simulation{
    #[new]
    pub(crate) fn new() -> Self{
        Self{
            units : Vec::new()
        }
    }
    

    pub(crate) fn find_best_unit(&mut self) -> (Vec<Vec<Vec<f64>>>, Vec<Vec<f64>>){
        let mut best_unit_score = f64::NEG_INFINITY;
        let mut best_unit: Option<&Unit> = None;

        for unit_copy in self.units.iter_mut(){
            if unit_copy.score.score > best_unit_score{
                best_unit_score = unit_copy.score.score;
                best_unit = Some(unit_copy);
                
            }

        }

        let unit = best_unit.expect("Generation is empty");

        return unit.nn.return_network_data();

        
    }
    fn create_simulation(&mut self , units_quantity: i32 ,weights_set : Vec<Vec<Vec<f64>>> , bias : Vec<Vec<f64>> , start_angle: f64){
        self.units = Vec::with_capacity(10_000);
        let mut unit = Unit::new();
        let weights_new =  weights_set.clone();
        let bias_new = bias.clone();
        unit.nn.init_network(weights_new.into_iter().zip(bias_new).collect());
        unit.cart.set_default();
        unit.pole.set_default(&unit.cart);
        unit.pole.angle = start_angle.to_radians();
        self.units.push(unit);
        for _ in 0.. units_quantity-1{
            let mut rng: SmallRng = rand::make_rng();
            let mut unit = Unit::new();
            let mut weights_new =  weights_set.clone();
            let mut bias_new = bias.clone();
            for weights in weights_new.iter_mut(){
                for weight in weights{
                    for weight2 in weight{
                        *weight2 += rng.random_range(-1.0..=1.0);
                    }
                }
            }
            for b_list in bias_new.iter_mut(){
                for b in b_list.iter_mut(){
                    *b += rng.random_range(-1.0..=1.0)
                }
            }
            unit.nn.init_network(weights_new.into_iter().zip(bias_new).collect());
            unit.cart.set_default();
            unit.pole.set_default(&unit.cart);
            unit.pole.angle = start_angle.to_radians();
            self.units.push(unit);
        }
    }

    pub(crate) fn get_generation_stats(
        &self,
        generation: u64,
    ) -> PyResult<String> {
        if self.units.is_empty() {
            return Err(
                pyo3::exceptions::PyValueError::new_err(
                    "Generation is empty"
                )
            );
        }

        let mut best_score = f64::NEG_INFINITY;
        let mut total_score = 0.0;
        let mut best_unit_index = 0;
        let mut max_balance_steps = 0;
        let mut total_balance_steps = 0;

        for (index, unit) in self.units.iter().enumerate() {
            let score = unit.score.score;

            if !score.is_finite() {
                return Err(
                    pyo3::exceptions::PyValueError::new_err(
                        "Invalid unit score"
                    )
                );
            }

            total_score += score;

            if score > best_score {
                best_score = score;
                best_unit_index = index;
            }

            let (max_steps, total_steps) =
                unit.score.get_statistics();

            max_balance_steps =
                max_balance_steps.max(max_steps);

            total_balance_steps += total_steps;
        }

        let stats = GenerationStats {
            generation,
            best_score,
            average_score: total_score / self.units.len() as f64,
            best_unit_index,
            max_balance_steps: max_balance_steps as u64,
            total_balance_steps: total_balance_steps as u64,
        };

        serde_json::to_string(&stats).map_err(|error|
            pyo3::exceptions::PyValueError::new_err(
                error.to_string()
            )
        )
    }


    pub(crate)fn reset_simulation(&mut self) -> (Vec<Vec<Vec<f64>>>, Vec<Vec<f64>>){
        let best_unit =self.find_best_unit();
        for unit in self.units.iter_mut(){
            unit.cart.set_default();
            unit.pole.set_default(&unit.cart);
            unit.score.reset_score();
        }
        
        return best_unit;
    }
    pub(crate)fn step(&mut self,mut buffer: PyReadwriteArray2<'_, f64>){
        let mut data = buffer.as_array_mut();
        for (index , unit) in &mut self.units.iter_mut().enumerate(){
            unit.step();
            data[[index , 0]] = unit.cart.cartx;
            data[[index , 1]] = unit.pole.x1;
            data[[index , 2]] = unit.pole.y1;
            
        }
    } 
        

}















#[pymodule]
fn rust_module(py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Simulation>()?;

    

    Ok(())
}


