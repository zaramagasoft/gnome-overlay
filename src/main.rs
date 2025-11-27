mod gpu_datas_smi;

pub mod data_format;
use gtk::prelude::*;
use gtk::{ Window, WindowType, Label, Fixed };
use core::f64;
use std::sync::{ Arc, Mutex };
use std::time::Duration;
use std::collections::HashMap;
use gpu_datas_smi::get_gpu_data;
use data_format::DataColor;

// Estado para calcular CPU correctamente
struct CpuState {
    prev_idle: u64,
    prev_total: u64,
}

fn main() {
    let mut metrics_gpu: HashMap<String, f64> = HashMap::new();

    gtk::init().expect("Failed to initialize GTK.");

    // Estado compartido para CPU
    let cpu_state = Arc::new(
        Mutex::new(CpuState {
            prev_idle: 0,
            prev_total: 0,
        })
    );

    let window = Window::new(WindowType::Popup);
    window.set_title("System Metrics Overlay");
    window.set_default_size(300, 120);

    // Posicionamiento automático
    if let Some(display) = gtk::gdk::Display::default() {
        if let Some(monitor) = display.primary_monitor() {
            let geometry = monitor.geometry();
            let width = geometry.width();
            window.move_(width - 320, 50);
        }
    }

    // Configuración del overlay
    window.set_keep_above(true);
    window.set_decorated(false);
    window.set_skip_taskbar_hint(true);
    window.set_skip_pager_hint(true);
    window.set_accept_focus(false);
    window.set_opacity(0.08);

    // Hacerlo tipo dock para mejor compatibilidad
    window.set_type_hint(gtk::gdk::WindowTypeHint::Dock);
    window.stick(); // Aparecer en todos los workspaces

    let fixed = Fixed::new();
    let label = Label::new(Some("CPU: 0.0%\nMEM: 0.0%\nALB1122 OVERLAY"));

    label.set_halign(gtk::Align::Start);
    label.set_margin_start(10);
    label.set_margin_top(10);

    fixed.add(&label);
    window.add(&fixed);

    window.show_all();

    //cerrar b derecho
    window.connect_button_press_event(|window, event| {
        if event.button() == 3 {
            // Botón derecho
            window.close();
        }
        glib::Propagation::Stop
    });

    // Actualizar métricas en tiempo real
    let label_clone = label.clone();
    let cpu_state_clone = Arc::clone(&cpu_state);
    glib::timeout_add_local(Duration::from_secs(2), move || {
        let cpu = calculate_real_cpu_usage(&cpu_state_clone).unwrap_or(0.0);
        let mem = read_memory_usage().unwrap_or(0.0);
        gpu_reading(&mut metrics_gpu);
        //añado Gputemp y otras metricas en hashmap //{"gpu_temperature": 29.0, "gpu_usage": 4.0, "gpu_memory_used": 1109.0}
        let gpu_temp = metrics_gpu.get("gpu_temperature");
        let gpu_temp = match gpu_temp {
            Some(v) => *v,
            None => 0.0,
        };
        let gpu_uso = metrics_gpu.get("gpu_usage").unwrap_or(&0.0);

        //intentamos usar data_format
        let mut data_format_gpu_temp: DataColor = DataColor {
            valor: gpu_temp,
            color_rgb: (0, 0, 0),
            temp: false,
            label_html: "".to_string(),
            label: "GpuTemp".to_string(),
        };
        data_format_gpu_temp.is_temp();

        let red_start = "<span foreground='red'>";
        let green_start = "<span foreground='green'>";
        let end_span = "</span>"; // Cierra la etiqueta

        let metrics = format!(
            "CPU: {red_start}{:.1}%{end_span}\nMEM: {:.1}%\nGPU_temp: {:.1} Cº\nGPU_%: {:.1} \nALB1122 OVERLAY",
            cpu,
            mem,
            gpu_temp,
            gpu_uso
        );
        //label_clone.set_text(&metrics);
        label_clone.set_markup(&metrics);
        // Puedes usar códigos hexadecimales o nombres de color.
        /* let red_start = "<span foreground='red'>";
let green_start = "<span foreground='green'>";
let end_span = "</span>"; // Cierra la etiqueta

let metrics = format!(
    "{red_start}CPU: {:.1}%{end_span}\n{green_start}MEM: {:.1}%{end_span}\nGPU_temp: {:.1} Cº\nGPU_%: {:.1} \nALB1122 OVERLAY",
    cpu,
    mem,
    gpu_temp,
    gpu_uso,
    // Usamos los nombres de las variables que definimos arriba
    red_start = red_start, 
    green_start = green_start,
    end_span = end_span,
); */

        // NOTA: Esta variable 'metrics' debe pasarse a la función de GNOME/GTK
        // que acepta Pango Markup (a menudo tiene un nombre como 'set_markup').
        glib::ControlFlow::Continue
    });

    // Eventos de cierre
    window.connect_delete_event(|_, _| {
        gtk::main_quit();
        glib::Propagation::Stop
    });

    window.connect_key_press_event(|window, key| {
        let keyval = key.keyval();
        if keyval == gtk::gdk::keys::constants::Escape {
            window.close();
        }
        glib::Propagation::Stop
    });
    //println!("{:?}",metrics_gpu);
    //{"gpu_temperature": 29.0, "gpu_usage": 4.0, "gpu_memory_used": 1109.0}
    println!("🎯 Overlay ejecutándose! Presiona btn derecho cerrar.");
    println!("🔥 Para probar CPU: ejecuta 'stress --cpu 4 --timeout 30s'");
    gtk::main();
}

fn calculate_real_cpu_usage(cpu_state: &Arc<Mutex<CpuState>>) -> Result<f32, std::io::Error> {
    let stats = std::fs::read_to_string("/proc/stat")?;
    let first_line = stats.lines().next().unwrap_or("");
    let values: Vec<&str> = first_line.split_whitespace().collect();

    if values.len() >= 5 {
        let user: u64 = values[1].parse().unwrap_or(0);
        let nice: u64 = values[2].parse().unwrap_or(0);
        let system: u64 = values[3].parse().unwrap_or(0);
        let idle: u64 = values[4].parse().unwrap_or(0);

        let total = user + nice + system + idle;

        let mut state = cpu_state.lock().unwrap();

        // Calcular diferencia con lectura anterior
        let total_diff = total - state.prev_total;
        let idle_diff = idle - state.prev_idle;

        // Guardar para la próxima vez
        state.prev_total = total;
        state.prev_idle = idle;

        if total_diff > 0 {
            let usage = (((total_diff - idle_diff) as f32) / (total_diff as f32)) * 100.0;
            return Ok(usage.max(0.0).min(100.0));
        }
    }

    Ok(0.0)
}

fn read_memory_usage() -> Result<f32, std::io::Error> {
    let meminfo = std::fs::read_to_string("/proc/meminfo")?;
    let mut mem_total = 0;
    let mut mem_available = 0;

    for line in meminfo.lines() {
        if line.starts_with("MemTotal:") {
            mem_total = line
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
        } else if line.starts_with("MemAvailable:") {
            mem_available = line
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
        }
    }

    if mem_total > 0 {
        let used = mem_total - mem_available;
        Ok(((used as f32) / (mem_total as f32)) * 100.0)
    } else {
        Ok(0.0)
    }
}
//metricas nvdia-smi
fn gpu_reading(metrics: &mut HashMap<String, f64>) {
    match get_gpu_data() {
        Ok(gpu_reading) => {
            //println!("\n🎮 NVIDIA GPU:");
            //println!("   Sensor: {}", gpu_reading.sensor_name);

            if let Some(temp) = gpu_reading.temperature {
                // println!("   Temperatura: {:.1}°C", temp);
                metrics.insert("gpu_temperature".to_string(), temp);
            }

            if let Some(usage) = gpu_reading.usage {
                // println!("   Uso: {:.1}%", usage);
                metrics.insert("gpu_usage".to_string(), usage);
            }

            if let (Some(used), Some(_total)) = (gpu_reading.memory_used, gpu_reading.memory_total) {
                // println!("   Memoria: {:.1} MB / {:.1} MB", used, total);
                metrics.insert("gpu_memory_used".to_string(), used);
            }
        }
        Err(e) => println!("❌ Error GPU: {}", e),
    }
}
