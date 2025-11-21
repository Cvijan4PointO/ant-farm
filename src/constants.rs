use macroquad::prelude::*;

// Ant constants
pub const NUM_ANTS: usize = 15;
pub const ANT_SPEED: f32 = 2.0;
pub const ANT_DOT_RADIUS: f32 = 3.0;
pub const ANT_DOT_SPACING: f32 = 8.0;
pub const VISION_CONE_ANGLE: f32 = std::f32::consts::PI * 2.0 / 3.0; // 120 degrees (60 each side)
pub const VISION_RANGE: f32 = 40.0;

// Terrain constants
pub const TUNNEL_WIDTH: f32 = 30.0;
pub const NUM_TUNNELS: usize = 8;
pub const TUNNEL_SEGMENT_LENGTH: f32 = 40.0;

// Food and pheromone constants
pub const NUM_FOOD: usize = 50;
pub const PHEROMONE_RADIUS: f32 = 2.5;
pub const PHEROMONE_DETECTION_RADIUS: f32 = 50.0;
pub const PHEROMONE_DECAY_TIME: f32 = 1200.0; // frames before pheromone disappears

// UI constants
pub const BUTTON_WIDTH: f32 = 150.0;
pub const BUTTON_HEIGHT: f32 = 30.0;
pub const BUTTON_PADDING: f32 = 10.0;

// Colors
pub const CLAY_COLOR: Color = Color::new(0.76, 0.60, 0.42, 1.0);
pub const TUNNEL_COLOR: Color = Color::new(0.25, 0.20, 0.15, 1.0);
pub const HOME_COLOR: Color = Color::new(0.2, 0.6, 1.0, 1.0);
pub const FOOD_COLOR: Color = Color::new(0.9, 0.7, 0.2, 1.0);
pub const PHEROMONE_RED: Color = Color::new(1.0, 0.0, 0.0, 0.6);
pub const PHEROMONE_GREEN: Color = Color::new(0.0, 1.0, 0.0, 0.6);
pub const PHEROMONE_YELLOW: Color = Color::new(1.0, 1.0, 0.0, 0.6);
