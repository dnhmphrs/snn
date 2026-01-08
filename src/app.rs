use egui::{Color32, ColorImage, TextureHandle, TextureOptions};

const MAP_WIDTH: usize = 24;
const MAP_HEIGHT: usize = 24;
const RENDER_WIDTH: usize = 320;
const RENDER_HEIGHT: usize = 200;

// Map: 0 = empty, 1-4 = different wall types
const MAP: [[u8; MAP_WIDTH]; MAP_HEIGHT] = [
    [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,2,2,2,2,0,0,0,0,0,0,0,3,3,3,3,0,0,0,0,1],
    [1,0,0,0,2,0,0,2,0,0,0,0,0,0,0,3,0,0,3,0,0,0,0,1],
    [1,0,0,0,2,0,0,2,0,0,0,0,0,0,0,3,0,0,3,0,0,0,0,1],
    [1,0,0,0,2,0,0,0,0,0,0,0,0,0,0,0,0,0,3,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,4,4,4,4,4,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,4,0,0,0,4,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,4,0,0,0,4,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,4,0,0,0,4,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,4,4,0,4,4,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,2,2,0,0,0,0,0,0,0,0,0,0,0,3,3,0,0,0,0,1],
    [1,0,0,0,2,2,0,0,0,0,0,0,0,0,0,0,0,3,3,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1],
    [1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],
];

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct TemplateApp {
    // Player position
    pos_x: f32,
    pos_y: f32,
    // Player direction vector
    dir_x: f32,
    dir_y: f32,
    // Camera plane (perpendicular to direction)
    plane_x: f32,
    plane_y: f32,
    
    #[serde(skip)]
    texture: Option<TextureHandle>,
    #[serde(skip)]
    frame_buffer: Vec<u8>,
    
    // Input state
    #[serde(skip)]
    move_forward: bool,
    #[serde(skip)]
    move_backward: bool,
    #[serde(skip)]
    strafe_left: bool,
    #[serde(skip)]
    strafe_right: bool,
    #[serde(skip)]
    turn_left: bool,
    #[serde(skip)]
    turn_right: bool,
}

impl Default for TemplateApp {
    fn default() -> Self {
        Self {
            // Start position
            pos_x: 12.0,
            pos_y: 12.0,
            // Initial direction (looking north)
            dir_x: -1.0,
            dir_y: 0.0,
            // Camera plane (FOV is determined by plane length)
            plane_x: 0.0,
            plane_y: 0.66, // 66 degree FOV
            
            texture: None,
            frame_buffer: vec![0; RENDER_WIDTH * RENDER_HEIGHT * 4],
            
            move_forward: false,
            move_backward: false,
            strafe_left: false,
            strafe_right: false,
            turn_left: false,
            turn_right: false,
        }
    }
}

impl TemplateApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
    
    fn get_wall_color(&self, wall_type: u8, side: bool) -> Color32 {
        let base_color = match wall_type {
            1 => Color32::from_rgb(180, 50, 50),   // Red walls (outer)
            2 => Color32::from_rgb(50, 180, 50),   // Green walls
            3 => Color32::from_rgb(50, 50, 180),   // Blue walls
            4 => Color32::from_rgb(180, 180, 50),  // Yellow walls
            _ => Color32::from_rgb(128, 128, 128), // Gray default
        };
        
        // Darken one side for depth perception
        if side {
            Color32::from_rgb(
                (base_color.r() as f32 * 0.7) as u8,
                (base_color.g() as f32 * 0.7) as u8,
                (base_color.b() as f32 * 0.7) as u8,
            )
        } else {
            base_color
        }
    }
    
    fn render_frame(&mut self) {
        // Clear frame buffer with ceiling (dark gray) and floor (darker gray)
        for y in 0..RENDER_HEIGHT {
            for x in 0..RENDER_WIDTH {
                let idx = (y * RENDER_WIDTH + x) * 4;
                if y < RENDER_HEIGHT / 2 {
                    // Ceiling - gradient from dark to lighter
                    let shade = 40 + (y as u8 / 4);
                    self.frame_buffer[idx] = shade;
                    self.frame_buffer[idx + 1] = shade;
                    self.frame_buffer[idx + 2] = shade + 20;
                } else {
                    // Floor - gradient from lighter to dark
                    let dist = y - RENDER_HEIGHT / 2;
                    let shade = 80 - (dist as u8 / 3).min(60);
                    self.frame_buffer[idx] = shade;
                    self.frame_buffer[idx + 1] = shade / 2;
                    self.frame_buffer[idx + 2] = shade / 3;
                }
                self.frame_buffer[idx + 3] = 255; // Alpha
            }
        }
        
        // Raycasting
        for x in 0..RENDER_WIDTH {
            // Calculate ray position and direction
            let camera_x = 2.0 * x as f32 / RENDER_WIDTH as f32 - 1.0;
            let ray_dir_x = self.dir_x + self.plane_x * camera_x;
            let ray_dir_y = self.dir_y + self.plane_y * camera_x;
            
            // Current map position
            let mut map_x = self.pos_x as i32;
            let mut map_y = self.pos_y as i32;
            
            // Length of ray from one x or y-side to next
            let delta_dist_x = if ray_dir_x == 0.0 { f32::MAX } else { (1.0 / ray_dir_x).abs() };
            let delta_dist_y = if ray_dir_y == 0.0 { f32::MAX } else { (1.0 / ray_dir_y).abs() };
            
            // Direction to step in x or y (+1 or -1)
            let step_x: i32;
            let step_y: i32;
            
            // Length of ray from current position to next x or y-side
            let mut side_dist_x: f32;
            let mut side_dist_y: f32;
            
            if ray_dir_x < 0.0 {
                step_x = -1;
                side_dist_x = (self.pos_x - map_x as f32) * delta_dist_x;
            } else {
                step_x = 1;
                side_dist_x = (map_x as f32 + 1.0 - self.pos_x) * delta_dist_x;
            }
            
            if ray_dir_y < 0.0 {
                step_y = -1;
                side_dist_y = (self.pos_y - map_y as f32) * delta_dist_y;
            } else {
                step_y = 1;
                side_dist_y = (map_y as f32 + 1.0 - self.pos_y) * delta_dist_y;
            }
            
            // DDA algorithm
            let mut hit = false;
            let mut side = false; // Was a NS or EW wall hit?
            
            while !hit {
                // Jump to next map square
                if side_dist_x < side_dist_y {
                    side_dist_x += delta_dist_x;
                    map_x += step_x;
                    side = false;
                } else {
                    side_dist_y += delta_dist_y;
                    map_y += step_y;
                    side = true;
                }
                
                // Check if ray hit a wall
                if map_x >= 0 && map_x < MAP_WIDTH as i32 && 
                   map_y >= 0 && map_y < MAP_HEIGHT as i32 {
                    if MAP[map_y as usize][map_x as usize] > 0 {
                        hit = true;
                    }
                } else {
                    hit = true; // Out of bounds
                }
            }
            
            // Calculate distance to wall (perpendicular to avoid fisheye)
            let perp_wall_dist = if !side {
                side_dist_x - delta_dist_x
            } else {
                side_dist_y - delta_dist_y
            };
            
            // Calculate wall height
            let line_height = if perp_wall_dist > 0.0 {
                (RENDER_HEIGHT as f32 / perp_wall_dist) as i32
            } else {
                RENDER_HEIGHT as i32
            };
            
            // Calculate draw start and end
            let mut draw_start = -line_height / 2 + RENDER_HEIGHT as i32 / 2;
            if draw_start < 0 { draw_start = 0; }
            let mut draw_end = line_height / 2 + RENDER_HEIGHT as i32 / 2;
            if draw_end >= RENDER_HEIGHT as i32 { draw_end = RENDER_HEIGHT as i32 - 1; }
            
            // Get wall type and color
            let wall_type = if map_x >= 0 && map_x < MAP_WIDTH as i32 && 
                               map_y >= 0 && map_y < MAP_HEIGHT as i32 {
                MAP[map_y as usize][map_x as usize]
            } else {
                1
            };
            
            let color = self.get_wall_color(wall_type, side);
            
            // Apply distance fog
            let fog_factor = (1.0 - perp_wall_dist / 20.0).max(0.2).min(1.0);
            let final_color = Color32::from_rgb(
                (color.r() as f32 * fog_factor) as u8,
                (color.g() as f32 * fog_factor) as u8,
                (color.b() as f32 * fog_factor) as u8,
            );
            
            // Draw the vertical line
            for y in draw_start..=draw_end {
                let idx = (y as usize * RENDER_WIDTH + x) * 4;
                self.frame_buffer[idx] = final_color.r();
                self.frame_buffer[idx + 1] = final_color.g();
                self.frame_buffer[idx + 2] = final_color.b();
                self.frame_buffer[idx + 3] = 255;
            }
        }
    }
    
    fn handle_input(&mut self, ctx: &egui::Context) {
        let move_speed: f32 = 0.08;
        let rot_speed: f32 = 0.05;
        
        ctx.input(|i| {
            self.move_forward = i.key_down(egui::Key::W) || i.key_down(egui::Key::ArrowUp);
            self.move_backward = i.key_down(egui::Key::S) || i.key_down(egui::Key::ArrowDown);
            self.strafe_left = i.key_down(egui::Key::A);
            self.strafe_right = i.key_down(egui::Key::D);
            self.turn_left = i.key_down(egui::Key::Q) || i.key_down(egui::Key::ArrowLeft);
            self.turn_right = i.key_down(egui::Key::E) || i.key_down(egui::Key::ArrowRight);
        });
        
        // Forward/backward movement
        if self.move_forward {
            let new_x = self.pos_x + self.dir_x * move_speed;
            let new_y = self.pos_y + self.dir_y * move_speed;
            if MAP[self.pos_y as usize][new_x as usize] == 0 {
                self.pos_x = new_x;
            }
            if MAP[new_y as usize][self.pos_x as usize] == 0 {
                self.pos_y = new_y;
            }
        }
        if self.move_backward {
            let new_x = self.pos_x - self.dir_x * move_speed;
            let new_y = self.pos_y - self.dir_y * move_speed;
            if MAP[self.pos_y as usize][new_x as usize] == 0 {
                self.pos_x = new_x;
            }
            if MAP[new_y as usize][self.pos_x as usize] == 0 {
                self.pos_y = new_y;
            }
        }
        
        // Strafing
        if self.strafe_left {
            let strafe_x = -self.dir_y;
            let strafe_y = self.dir_x;
            let new_x = self.pos_x + strafe_x * move_speed;
            let new_y = self.pos_y + strafe_y * move_speed;
            if MAP[self.pos_y as usize][new_x as usize] == 0 {
                self.pos_x = new_x;
            }
            if MAP[new_y as usize][self.pos_x as usize] == 0 {
                self.pos_y = new_y;
            }
        }
        if self.strafe_right {
            let strafe_x = self.dir_y;
            let strafe_y = -self.dir_x;
            let new_x = self.pos_x + strafe_x * move_speed;
            let new_y = self.pos_y + strafe_y * move_speed;
            if MAP[self.pos_y as usize][new_x as usize] == 0 {
                self.pos_x = new_x;
            }
            if MAP[new_y as usize][self.pos_x as usize] == 0 {
                self.pos_y = new_y;
            }
        }
        
        // Rotation
        if self.turn_left {
            let old_dir_x = self.dir_x;
            self.dir_x = self.dir_x * rot_speed.cos() - self.dir_y * rot_speed.sin();
            self.dir_y = old_dir_x * rot_speed.sin() + self.dir_y * rot_speed.cos();
            let old_plane_x = self.plane_x;
            self.plane_x = self.plane_x * rot_speed.cos() - self.plane_y * rot_speed.sin();
            self.plane_y = old_plane_x * rot_speed.sin() + self.plane_y * rot_speed.cos();
        }
        if self.turn_right {
            let old_dir_x = self.dir_x;
            self.dir_x = self.dir_x * (-rot_speed).cos() - self.dir_y * (-rot_speed).sin();
            self.dir_y = old_dir_x * (-rot_speed).sin() + self.dir_y * (-rot_speed).cos();
            let old_plane_x = self.plane_x;
            self.plane_x = self.plane_x * (-rot_speed).cos() - self.plane_y * (-rot_speed).sin();
            self.plane_y = old_plane_x * (-rot_speed).sin() + self.plane_y * (-rot_speed).cos();
        }
    }
    
    fn draw_minimap(&self, ui: &mut egui::Ui) {
        let (response, painter) = ui.allocate_painter(
            egui::vec2(120.0, 120.0),
            egui::Sense::hover(),
        );
        
        let rect = response.rect;
        let cell_size = 5.0;
        let offset_x = rect.min.x;
        let offset_y = rect.min.y;
        
        // Draw map cells
        for y in 0..MAP_HEIGHT {
            for x in 0..MAP_WIDTH {
                let cell_rect = egui::Rect::from_min_size(
                    egui::pos2(offset_x + x as f32 * cell_size, offset_y + y as f32 * cell_size),
                    egui::vec2(cell_size, cell_size),
                );
                
                let color = if MAP[y][x] > 0 {
                    self.get_wall_color(MAP[y][x], false)
                } else {
                    Color32::from_rgb(40, 40, 40)
                };
                
                painter.rect_filled(cell_rect, 0.0, color);
            }
        }
        
        // Draw player position
        let player_pos = egui::pos2(
            offset_x + self.pos_x * cell_size,
            offset_y + self.pos_y * cell_size,
        );
        painter.circle_filled(player_pos, 3.0, Color32::WHITE);
        
        // Draw player direction
        let dir_end = egui::pos2(
            player_pos.x + self.dir_x * 8.0,
            player_pos.y + self.dir_y * 8.0,
        );
        painter.line_segment([player_pos, dir_end], egui::Stroke::new(2.0, Color32::YELLOW));
    }
}

impl eframe::App for TemplateApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle input
        self.handle_input(ctx);
        
        // Render the 3D view
        self.render_frame();
        
        // Create or update texture
        let image = ColorImage::from_rgba_unmultiplied(
            [RENDER_WIDTH, RENDER_HEIGHT],
            &self.frame_buffer,
        );
        
        self.texture = Some(ctx.load_texture(
            "game_view",
            image,
            TextureOptions::NEAREST,
        ));
        
        // Request continuous repainting for smooth movement
        ctx.request_repaint();
        
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                let is_web = cfg!(target_arch = "wasm32");
                if !is_web {
                    ui.menu_button("File", |ui| {
                        if ui.button("Quit").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.add_space(16.0);
                }
                egui::widgets::global_theme_preference_buttons(ui);
            });
        });

        egui::SidePanel::right("info_panel").min_width(140.0).show(ctx, |ui| {
            ui.heading("Dungeon Crawler");
            ui.separator();
            
            ui.label("Controls:");
            ui.label("W/↑ - Forward");
            ui.label("S/↓ - Backward");
            ui.label("A - Strafe Left");
            ui.label("D - Strafe Right");
            ui.label("Q/← - Turn Left");
            ui.label("E/→ - Turn Right");
            
            ui.separator();
            ui.label(format!("Pos: ({:.1}, {:.1})", self.pos_x, self.pos_y));
            
            ui.separator();
            ui.label("Minimap:");
            self.draw_minimap(ui);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(texture) = &self.texture {
                // Scale to fit the panel while maintaining aspect ratio
                let available = ui.available_size();
                let aspect = RENDER_WIDTH as f32 / RENDER_HEIGHT as f32;
                
                let size = if available.x / available.y > aspect {
                    egui::vec2(available.y * aspect, available.y)
                } else {
                    egui::vec2(available.x, available.x / aspect)
                };
                
                ui.centered_and_justified(|ui| {
                    ui.image(egui::load::SizedTexture::new(texture.id(), size));
                });
            }
        });
    }
}