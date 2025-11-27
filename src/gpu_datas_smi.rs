use std::process::Command;
use std::str;

#[derive(Debug)]
pub struct GpuReading {
    pub _sensor_name: String,
    pub temperature: Option<f64>,
    pub usage: Option<f64>,
    pub memory_used: Option<f64>,
    pub memory_total: Option<f64>,
}

impl GpuReading {
    pub fn new() -> Self {
        GpuReading {
            _sensor_name: "NVIDIA GPU".to_string(),
            temperature: None,
            usage: None,
            memory_used: None,
            memory_total: None,
        }
    }
}

pub fn get_gpu_data() -> Result<GpuReading, Box<dyn std::error::Error>> {
    let mut gpu_reading = GpuReading::new();

    // Ejecutar nvidia-smi y obtener temperatura
    if let Ok(output) = Command::new("nvidia-smi")
        .args(&[
            "--query-gpu=temperature.gpu,utilization.gpu,memory.used,memory.total",
            "--format=csv,noheader,nounits"
        ])
        .output() {
        
        if output.status.success() {
            let result = str::from_utf8(&output.stdout)?;
            let values: Vec<&str> = result.trim().split(',').collect();
            
            if values.len() >= 4 {
                // Parsear temperatura
                gpu_reading.temperature = values[0].trim().parse::<f64>().ok();
                
                // Parsear uso de GPU
                gpu_reading.usage = values[1].trim().parse::<f64>().ok();
                
                // Parsear memoria usada (en MB)
                gpu_reading.memory_used = values[2].trim().parse::<f64>().ok();
                
                // Parsear memoria total (en MB)
                gpu_reading.memory_total = values[3].trim().parse::<f64>().ok();
            }
        }
    }
    
    Ok(gpu_reading)
}