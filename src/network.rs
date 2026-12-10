use std::{f64, result, vec};

use rand::RngExt;
use rand::rngs::SmallRng;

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
        self.weights_list.clear();
        for weight in weights{
            self.weights_list.push(weight);
        }
    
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
    weights : Vec<Vec<f64>>,

}
// Env1ce : layer initialization and functions
impl Layer{
    pub (crate) fn new() -> Self{


        Self
        {
            layer  : Vec::new(),
            weights: Vec::new(),
           
        }

    }
    // Env1ce : setting neuro's weights in layer
    fn set_layer_weights(&mut self , weights : Vec<Vec<f64>> ,  ){
        self.weights.clear();
        for weight in weights{
            self.weights.push(weight);
        }
    }
    // Env1ce : filling layer with neurons n-quantity
    fn fill_layer(&mut self , neuron_quantity : i32 ,bias : Vec<f64>){
        for i  in 0..neuron_quantity{
            let mut neuron = Neuron::new();

            neuron.set_neuron(self.weights[i as usize].clone() , bias[i as usize]);
            
            self.layer.push(neuron);
        }
    }
    // Env1ce : layer result
    fn calculate_z(&mut self , layer_data : &[f64]) -> Vec<f64>{
        
        let mut results: Vec<f64> = Vec::new();
        for neuron in self.layer.iter_mut() {
            let neuron_copy = neuron.calculate_vector(layer_data);
            results.push(neuron_copy);
        }
        return results;
    }
}
//
// Env1ce : percepton data
pub(crate) struct NeuronNetwork{

    // Setting neuron weights
    perceptron : Vec<Layer>,
    network_data : Vec<(Vec<Vec<f64>> , Vec<f64>)>,
    incoming_data : Vec<f64>,

}
//
// Env1ce : percepton functions
impl NeuronNetwork{
    pub (crate) fn new() -> Self{
        Self
        {   

            perceptron : Vec::new(),
            network_data : Vec::new(),
            incoming_data : Vec::new()
        }
    }
    //
    // Env1ce : initializate 1 perceptron
    pub (crate)fn init_network(&mut self , network_data : Vec<(Vec<Vec<f64>> , Vec<f64>)>){
        self.perceptron.clear();
        self.network_data.clear();
        self.network_data = network_data.clone();
        for (weights , bias) in network_data{
            let mut layer = Layer::new();
            layer.set_layer_weights(weights);
            layer.fill_layer(bias.len() as i32, bias);
            self.perceptron.push(layer);
        }

    }
    // 
    // Env1ce : putting data in vector for perceptron
    pub (crate)fn set_data_vector(&mut self){
        self.incoming_data.clear();
        for var in variables{
            self.incoming_data.push(var);
        }

    }
    //
    // Env1ce : calculate action by incoming data and weights
    pub (crate)fn calculate_action(&mut self) ->f64{
        self.set_data_vector();
        let mut data = self.incoming_data.clone();
        for layer in self.perceptron.iter_mut(){
            data = layer.calculate_z(&data);
        }
        return data[0];
    }
    //
    // Env1ce : return network data if we need weights and bias
    pub(crate) fn return_network_data(&self) -> (Vec<Vec<Vec<f64>>>, Vec<Vec<f64>>){

        return self.network_data.iter().cloned().unzip();
    }

}
