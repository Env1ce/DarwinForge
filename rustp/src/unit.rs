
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
    fn step(&mut self , data :Vec<f64>){


        self.nn.set_data_vector(data);

        self.score.check_situation(&mut self.cart, &mut self.pole);
        self.score.calculate_score();

        
    }
}