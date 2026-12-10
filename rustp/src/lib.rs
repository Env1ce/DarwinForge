
use pyo3::types::tuple;
use rand::RngExt;
use rand::rngs::SmallRng;
use pyo3::prelude::*;
use pyo3::wrap_pyfunction;
mod score_module;
mod network;
mod unit;
use unit::Unit;
use network::NeuronNetwork;
use crate::score_module::ScoreSystem;



#[pyclass]
struct Simulation{
    units : Vec<Unit>,

}

#[pymethods]
impl Population{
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
    fn create_unit(&mut self , weights_set : Vec<Vec<Vec<f64>>> , bias : Vec<Vec<f64>> ){

        let mut unit = Unit::new();
        let weights_new =  weights_set.clone();
        let bias_new = bias.clone();
        unit.nn.init_network(weights_new.into_iter().zip(bias_new).collect());
        self.units.push(unit);

    }
    fn create_changed_unit(&mut self , weights_set : Vec<Vec<Vec<f64>>> , bias : Vec<Vec<f64>>) {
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
            return unit;

    }
    fn create_population(&mut self , units_quantity: i32 ,weights_set : Vec<Vec<Vec<f64>>> , bias : Vec<Vec<f64>> , start_angle: f64){
        

        self.units = Vec::with_capacity(10_000);
        self.units.push(self.create_unit(weights_set , bias));


        for _ in 0.. units_quantity-1{

            self.units.push(self.create_changed_unit(weights_set , bias));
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
            unit.score.reset_score();
        }
        
        return best_unit;
    }
    pub(crate)fn step(&mut self, data : Vec<f64>){

        for (index , unit) in &mut self.units.iter_mut().enumerate(){
            unit.step(data);            
        }
    } 
        

}















#[pymodule]
fn rust_module(py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Simulation>()?;

    

    Ok(())
}


