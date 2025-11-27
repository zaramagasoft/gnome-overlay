pub struct DataColor {
    pub valor: f64,
    pub color_rgb: (u32, u32, u32),
    pub temp: bool,
    pub label_html: String,
    pub label: String,
}
impl DataColor {
    //compruebo si es temp o usage
    pub fn is_temp(&mut self) {
        if self.label.contains("temp") {
            self.temp = true;
        } else {
            self.temp = false;
        }
    }
    //aplico color
    pub fn change_color(&mut self) {
        if self.temp {
            //se que es una temp
            match self.valor {
                v if v > 0.0 && v <= 35.0 => {
                    self.color_rgb = (0, 0, 255);
                    self.label_html="<span foreground='blue'>".to_string();
                }
                v if v > 35.1 && v <= 45.0 => {
                    self.color_rgb = (0, 255, 0);
                    self.label_html="<span foreground='green'>".to_string();
                }
                v if v > 45.1 && v <= 65.0 => {
                    self.color_rgb = (253, 253, 150);
                    self.label_html="<span foreground='yellow'>".to_string();
                }
                v if v > 65.1 && v <= 95.0 => {
                    self.color_rgb = (255, 0, 0);
                    self.label_html="<span foreground='red'>".to_string();
                }

                _ => {
                    self.color_rgb = (0, 0, 0);
                    self.label_html="<span foreground='black'>".to_string();
                }
            }
        } else {//se que es un uso%
            match self.valor {
                v if v > 0.0 && v <= 5.0 => {
                    self.color_rgb = (0, 0, 255);
                    self.label_html="<span foreground='blue'>".to_string();
                }
                v if v > 5.1 && v <= 15.0 => {
                    self.color_rgb = (0, 255, 0);
                    self.label_html="<span foreground='green'>".to_string();
                }
                v if v > 15.1 && v <= 45.0 => {
                    self.color_rgb = (253, 253, 150);
                    self.label_html="<span foreground='yellow'>".to_string();
                }
                v if v > 45.1 && v <= 95.0 => {
                    self.color_rgb = (255, 0, 0);
                    self.label_html="<span foreground='red'>".to_string();
                }

                _ => {
                    self.color_rgb = (0, 0, 0);
                    self.label_html="<span foreground='black'>".to_string();
                }
            }
        }
    }
}
