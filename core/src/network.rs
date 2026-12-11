
// Env1ce : neuron variables
struct Neuron{
    weights_list : Vec<f64>,
    z : f64,
    b : f64,
    a : f64,
}
//
// Env1ce : neuron initialization and functions
impl Neuron{
    // initialization
    pub(crate) fn new() -> Self{

        Self
        {
            weights_list : Vec::new(),
            z     : 0.0,
            b     : 0.0,
            a     : 0.0,
        }
    } 
    //
    // Env1ce : setting neuron weights and bias
    fn set_neuron(&mut self , weights : Vec<f64> ,bias: f64){

        self.b = bias;
        self.weights_list = weights;

    }
    //
    // Env1ce : calculate neuron by data weights and increases or decreases by bias
    fn calculate_vector(&mut self , incoming_data: &[f64]) -> f64{
        
        if incoming_data.len() != self.weights_list.len(){
            panic!("Incoming data number does not match weight's number.")
        }

        self.z = 0.0;
        for i in 0..incoming_data.len(){

            self.z += self.weights_list[i] * incoming_data[i];
        }

        self.z += self.b;
        self.a = self.z.tanh();
        
        return self.a;
    }
}
// Env1ce : layer data
struct Layer{
    layer   : Vec<Neuron>,
    result  : Vec<f64>
}
// Env1ce : layer initialization and functions
impl Layer{
    pub (crate) fn new() -> Self{


        Self
        {
            layer  : Vec::new(),
            result : Vec::new(),
            
        }

    }
    // Env1ce : setting neuro's weights in layer

    // Env1ce : filling layer with neurons n-quantity
    fn fill_layer(&mut self , weights : Vec<Vec<f64>> ,bias : Vec<f64>){
        for (w , b) in weights.into_iter().zip(bias){
            let mut neuron = Neuron::new();

            neuron.set_neuron(w , b);
            
            self.layer.push(neuron);
        }
    }
    // Env1ce : layer result
    fn calculate_z(&mut self, layer_data: &[f64], result: &mut Vec<f64>){
        
        result.clear();
        for neuron in self.layer.iter_mut() {
            let neuron_copy = neuron.calculate_vector(layer_data);
            result.push(neuron_copy);
        }
    }
}
//
// Env1ce : percepton data
pub(crate) struct NeuronNetwork{

    // Setting neuron weights
    perceptron : Vec<Layer>,
    network_data : Vec<(Vec<Vec<f64>> , Vec<f64>)>,
    buffer : Vec<f64>,

}
//
// Env1ce : percepton functions
impl NeuronNetwork{
    pub (crate) fn new() -> Self{
        Self
        {   

            perceptron : Vec::new(),
            network_data : Vec::new(), 
            buffer : Vec::new(),

        }
    }
    //
    // Env1ce : initializate 1 perceptron
    pub (crate)fn init_network(&mut self , network_data : Vec<(Vec<Vec<f64>> , Vec<f64>)>){
        if network_data.is_empty() {
            panic!("Network is empty.")
        }
        for (weights, bias) in &network_data {
            if weights.is_empty(){
                panic!("Network is empty.")
            }
            if weights.len() != bias.len(){
                panic!("Weights quantity does not match bias quantity.")
            }
        }
        self.perceptron.clear();

        self.network_data = network_data.clone();
        for (weights , bias) in network_data{
            let mut layer = Layer::new();

            layer.fill_layer(weights , bias);
            self.perceptron.push(layer);
        }

    }
    //
    // Env1ce : calculate action by incoming data and weights
    pub (crate)fn calculate_action(&mut self , data : Vec<f64>) ->Vec<f64>{

        let mut data = data;
        
        for layer in self.perceptron.iter_mut(){
            layer.calculate_z(&data ,&mut self.buffer);

            std::mem::swap(&mut data, &mut self.buffer);
        }
        return data;
    }
    //
    // Env1ce : return network data if we need weights and bias
    pub(crate) fn return_network_data(&self) -> (Vec<Vec<Vec<f64>>>, Vec<Vec<f64>>){

        return self.network_data.iter().cloned().unzip();
    }

}
