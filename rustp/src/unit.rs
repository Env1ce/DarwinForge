use crate::network::NeuronNetwork;

pub(crate) struct Unit{

    pub(crate) score: f64,
    pub(crate) nn : NeuronNetwork,
   
}

impl Unit{
    pub(crate)fn new() -> Self {
        Self { 
               score:0.0,
               nn:NeuronNetwork::new(),

            }
    }
    pub(crate)fn step(&mut self , data :Vec<f64>) -> Vec<f64>{
        return self.nn.calculate_action(data)
    }
}