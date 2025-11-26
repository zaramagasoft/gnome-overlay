use gtk::prelude::*;
use gtk::{Window, WindowType, Label, Fixed};
// ELIMINA: use glib::Inhibit;  ← Esta línea sobra
use std::time::Duration;

fn main() {
    gtk::init().expect("Failed to initialize GTK.");
    
    let window = Window::new(WindowType::Popup);
    window.set_title("System Metrics Overlay");
    window.set_default_size(300, 120);
    
    // Posicionamiento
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
    window.set_opacity(0.85);
    
    let fixed = Fixed::new();
    let label = Label::new(Some("CPU: --%\nMEM: --%\nSYS: --%"));
    
    label.set_halign(gtk::Align::Start);
    label.set_margin_start(10);
    label.set_margin_top(10);
    
    fixed.add(&label);
    window.add(&fixed);
    
    window.show_all();
    
    // Actualizar métricas
    glib::timeout_add_local(Duration::from_secs(1), move || {
        let metrics = get_system_metrics();
        label.set_text(&metrics);
        glib::ControlFlow::Continue
    });
    
    // Eventos - CORREGIDO: usar gtk::Inhibit
    window.connect_delete_event(|_, _| {
        gtk::main_quit();
        glib::Propagation::Stop  // ← Cambiado aquí
    });
    
  window.connect_key_press_event(|window, key| {
    let keyval = key.keyval();
    if keyval == gtk::gdk::keys::constants::Escape {
        window.close();
    }
    glib::Propagation::Stop
});
    
    println!("Overlay ejecutándose! Presiona Esc para cerrar.");
    gtk::main();
}

// Las funciones de métricas se mantienen igual...
fn get_system_metrics() -> String {
    let cpu = read_cpu_usage().unwrap_or(0.0);
    let mem = read_memory_usage().unwrap_or(0.0);
    
    format!("CPU: {:.1}%\nMEM: {:.1}%\nSYS: Running", cpu, mem)
}

fn read_cpu_usage() -> Result<f32, std::io::Error> {
    let stats = std::fs::read_to_string("/proc/stat")?;
    let first_line = stats.lines().next().unwrap_or("");
    let values: Vec<&str> = first_line.split_whitespace().collect();
    
    if values.len() >= 5 {
        let user: u64 = values[1].parse().unwrap_or(0);
        let nice: u64 = values[2].parse().unwrap_or(0);
        let system: u64 = values[3].parse().unwrap_or(0);
        let idle: u64 = values[4].parse().unwrap_or(0);
        
        let total = user + nice + system + idle;
        if total > 0 {
            return Ok((user + nice + system) as f32 / total as f32 * 100.0);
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
            mem_total = line.split_whitespace()
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
        } else if line.starts_with("MemAvailable:") {
            mem_available = line.split_whitespace()
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
        }
    }
    
    if mem_total > 0 {
        let used = mem_total - mem_available;
        Ok(used as f32 / mem_total as f32 * 100.0)
    } else {
        Ok(0.0)
    }
}