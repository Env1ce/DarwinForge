struct Unit{

    score: ScoreSystem,
    nn : NeuronNetwork,
   
}

impl Unit{
    fn new() -> Self {
        Self { 
               score:ScoreSystem::new(),
               nn:NeuronNetwork::new(),

            }
    }
    fn step(&mut self , data :Vec<f64>) -> Vec<f64>{
        return self.nn.calculate_action(data)
    }
}