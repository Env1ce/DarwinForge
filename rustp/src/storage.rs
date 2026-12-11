use serde::{Serialize, Deserialize};
#[derive(Serialize, Deserialize)]
pub(crate) struct NetworkSave{
    version : u32,
    weights : Vec<Vec<Vec<f64>>>,
    bias    : Vec<Vec<f64>>
}

impl NetworkSave{
    pub(crate) fn new (&self ,version : u32 , weights : Vec<Vec<Vec<f64>>> , bias : Vec<Vec<f64>>) -> Self{
        Self { version:version, weights, bias }
    }
    pub(crate) fn convert_json(&self) -> Result<String , serde_json::Error>{
        serde_json::to_string_pretty(self)
    }
    pub(crate) fn from_json(data : &str)-> Result<Self, serde_json::Error>{
        serde_json::from_str(data)
    }
    pub(crate) fn save_network(&self , path: &str) -> Result<(), Box<dyn std::error::Error>>{
        let json = self.convert_json()?;
        std::fs::write(path , json)?;
        Ok(())
    }
    pub(crate) fn load_json(path: &str) -> Result<Self , Box<dyn std::error::Error>>{
        let file = std::fs::read_to_string(path)?;
        Ok(Self::from_json(&file)?)
    }
}