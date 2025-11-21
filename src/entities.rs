use macroquad::prelude::*;
use ::rand::Rng;
use crate::constants::*;
use crate::terrain::Terrain;

#[derive(Clone, Copy, PartialEq)]
pub enum PheromoneType {
    Red,    // Dead end
    Green,  // Food source
    Yellow, // Home
}

pub struct Pheromone {
    pub x: f32,
    pub y: f32,
    pub pheromone_type: PheromoneType,
    pub age: f32,
    ant_id: usize,
}

impl Pheromone {
    pub fn new(x: f32, y: f32, pheromone_type: PheromoneType, ant_id: usize) -> Self {
        Self {
            x,
            y,
            pheromone_type,
            age: 0.0,
            ant_id,
        }
    }

    pub fn update(&mut self) {
        self.age += 1.0;
    }

    pub fn is_expired(&self) -> bool {
        self.age > PHEROMONE_DECAY_TIME
    }

    pub fn draw(&self) {
        let alpha = (1.0 - self.age / PHEROMONE_DECAY_TIME).max(0.0);
        let color = match self.pheromone_type {
            PheromoneType::Red => Color::new(1.0, 0.0, 0.0, alpha * 0.6),
            PheromoneType::Green => Color::new(0.0, 1.0, 0.0, alpha * 0.6),
            PheromoneType::Yellow => Color::new(1.0, 1.0, 0.0, alpha * 0.6),
        };
        draw_circle(self.x, self.y, PHEROMONE_RADIUS, color);
    }
}

pub struct Home {
    pub x: f32,
    pub y: f32,
    pub food_collected: usize,
}

impl Home {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            food_collected: 0,
        }
    }

    pub fn draw(&self) {
        // Draw large circle for home
        draw_circle(self.x, self.y, 15.0, HOME_COLOR);

        // Draw "H" text
        let text = "H";
        let font_size = 20.0;
        let text_dim = measure_text(text, None, font_size as u16, 1.0);
        draw_text(text, self.x - text_dim.width / 2.0, self.y + text_dim.height / 2.0, font_size, WHITE);

        // Draw food count
        if self.food_collected > 0 {
            let count_text = format!("{}", self.food_collected);
            let count_dim = measure_text(&count_text, None, 16, 1.0);
            draw_text(&count_text, self.x - count_dim.width / 2.0, self.y + 25.0, 16.0, WHITE);
        }
    }
}

pub struct Food {
    pub x: f32,
    pub y: f32,
    pub collected: bool,
}

impl Food {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            collected: false,
        }
    }

    pub fn draw(&self) {
        if !self.collected {
            draw_circle(self.x, self.y, 4.0, FOOD_COLOR);
        }
    }
}

#[derive(Clone)]
pub struct Ant {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub velocity_x: f32,
    pub velocity_y: f32,
    pub carrying_food: bool,
    frames_since_last_pheromone: u32,
    stuck_counter: u32,
    exploration_bias: f32,
    cooldown_timer: u32,
    last_pheromone_strength: f32,
}

impl Ant {
    pub fn new(id: usize, terrain: &Terrain, screen_width: f32, screen_height: f32) -> Self {
        let mut rng = ::rand::thread_rng();

        // Find a random position inside a tunnel
        let (x, y) = loop {
            let test_x = rng.gen_range(0.0..screen_width);
            let test_y = rng.gen_range(0.0..screen_height);

            if terrain.is_in_tunnel(test_x, test_y) {
                break (test_x, test_y);
            }
        };

        // Random direction
        let angle = rng.gen_range(0.0..std::f32::consts::TAU);
        let velocity_x = angle.cos() * ANT_SPEED;
        let velocity_y = angle.sin() * ANT_SPEED;

        Self {
            id,
            x,
            y,
            velocity_x,
            velocity_y,
            carrying_food: false,
            frames_since_last_pheromone: 0,
            stuck_counter: 0,
            exploration_bias: rng.gen_range(0.5..1.0),
            cooldown_timer: 100,
            last_pheromone_strength: 0.0,
        }
    }

    pub fn update(&mut self, terrain: &Terrain, home: &Home, food_items: &[Food],
              pheromones: &[Pheromone], _other_ants: &[Ant], screen_width: f32, screen_height: f32) -> Option<Pheromone> {
        self.frames_since_last_pheromone += 1;
        let mut new_pheromone = None;

        // Handle cooldown timer (resting at home after delivery)
        if self.cooldown_timer > 0 {
            self.cooldown_timer -= 1;
            // Stay near home while cooling down
            let dist_to_home = ((self.x - home.x).powi(2) + (self.y - home.y).powi(2)).sqrt();
            if dist_to_home > 25.0 {
                // Move back towards home
                let angle = (home.y - self.y).atan2(home.x - self.x);
                self.x += angle.cos() * ANT_SPEED * 0.5;
                self.y += angle.sin() * ANT_SPEED * 0.5;
            }
            return None; // Don't do anything else while cooling down
        }

        // Check for home collision
        let dist_to_home = ((self.x - home.x).powi(2) + (self.y - home.y).powi(2)).sqrt();
        if dist_to_home < 20.0 && self.carrying_food {
            self.carrying_food = false;
            // Successfully delivered food! Take a break before going out again
            self.cooldown_timer = 60; // Wait 1 second at 60fps
        }

        // Scan for food in vision cone and move toward it
        if !self.carrying_food {
            self.scan_for_food(food_items);
        }

        // Use radar-based navigation: scan vision cone for pheromones and obstacles
        self.radar_navigate(pheromones, home, terrain);

        // Try to move forward
        let new_x = self.x + self.velocity_x;
        let new_y = self.y + self.velocity_y;

        // Check if new position is still in a tunnel
        if terrain.is_in_tunnel(new_x, new_y)
            && new_x > 0.0 && new_x < screen_width
            && new_y > 0.0 && new_y < screen_height {
            // Move is valid
            self.x = new_x;
            self.y = new_y;
            self.stuck_counter = 0;
        } else {
            // Hit obstacle - turn to find clear path
            self.stuck_counter += 1;

            if self.stuck_counter > 5 && self.frames_since_last_pheromone > 20 {
                new_pheromone = Some(Pheromone::new(self.x, self.y, PheromoneType::Red, self.id));
                self.frames_since_last_pheromone = 0;
            }

            // Turn to find clear path
            let mut rng = ::rand::thread_rng();
            let current_angle = self.velocity_y.atan2(self.velocity_x);
            let turn_direction = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
            let new_angle = current_angle + turn_direction * 0.5;
            self.velocity_x = new_angle.cos() * ANT_SPEED;
            self.velocity_y = new_angle.sin() * ANT_SPEED;
        }

        // Drop pheromone trail periodically
        if self.frames_since_last_pheromone > 25 && new_pheromone.is_none() {
            if !self.carrying_food {
                // Exploring/searching - leave YELLOW trail (path FROM home)
                new_pheromone = Some(Pheromone::new(self.x, self.y, PheromoneType::Yellow, self.id));
            } else {
                // Carrying food - leave GREEN trail (path TO food location)
                new_pheromone = Some(Pheromone::new(self.x, self.y, PheromoneType::Green, self.id));
            }
            self.frames_since_last_pheromone = 0;
        }

        new_pheromone
    }

    fn scan_for_food(&mut self, food_items: &[Food]) {
        let current_angle = self.velocity_y.atan2(self.velocity_x);
        let half_cone = VISION_CONE_ANGLE / 2.0;

        // Find closest food item in vision cone
        let mut closest_food: Option<(f32, f32)> = None;
        let mut closest_dist = f32::MAX;

        for food in food_items {
            if food.collected {
                continue;
            }

            let dx = food.x - self.x;
            let dy = food.y - self.y;
            let dist = (dx * dx + dy * dy).sqrt();

            // Check if food is within vision range
            if dist < VISION_RANGE * 1.5 {
                let angle_to_food = dy.atan2(dx);
                let mut angle_diff = angle_to_food - current_angle;

                // Normalize to -PI to PI
                while angle_diff > std::f32::consts::PI {
                    angle_diff -= 2.0 * std::f32::consts::PI;
                }
                while angle_diff < -std::f32::consts::PI {
                    angle_diff += 2.0 * std::f32::consts::PI;
                }

                // Check if food is within vision cone
                if angle_diff.abs() < half_cone {
                    if dist < closest_dist {
                        closest_food = Some((food.x, food.y));
                        closest_dist = dist;
                    }
                }
            }
        }

        // If food is detected in cone, steer strongly toward it
        if let Some((food_x, food_y)) = closest_food {
            let dx = food_x - self.x;
            let dy = food_y - self.y;
            let angle_to_food = dy.atan2(dx);

            let mut angle_diff = angle_to_food - current_angle;

            // Normalize
            while angle_diff > std::f32::consts::PI {
                angle_diff -= 2.0 * std::f32::consts::PI;
            }
            while angle_diff < -std::f32::consts::PI {
                angle_diff += 2.0 * std::f32::consts::PI;
            }

            // Strong attraction to food - overrides pheromones
            let turn_amount = (angle_diff * 0.8).clamp(-0.6, 0.6);
            let new_angle = current_angle + turn_amount;

            self.velocity_x = new_angle.cos() * ANT_SPEED;
            self.velocity_y = new_angle.sin() * ANT_SPEED;
        }
    }

    fn radar_navigate(&mut self, pheromones: &[Pheromone], home: &Home, _terrain: &Terrain) {
        let mut rng = ::rand::thread_rng();

        // Current direction the ant is facing
        let current_angle = self.velocity_y.atan2(self.velocity_x);

        // Determine which pheromone type to follow
        let target_type = if self.carrying_food {
            PheromoneType::Yellow // Follow yellow to get home
        } else {
            PheromoneType::Green // Follow green to find food
        };

        // Scan the 120-degree forward vision cone (60 degrees each side)
        let mut best_pheromone: Option<&Pheromone> = None;
        let mut best_score = f32::MIN;

        for pheromone in pheromones {
            if pheromone.pheromone_type != target_type {
                continue;
            }

            let dx = pheromone.x - self.x;
            let dy = pheromone.y - self.y;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist < PHEROMONE_DETECTION_RADIUS && dist > 3.0 {
                // Check if pheromone is within the 120-degree vision cone
                let angle_to_pheromone = dy.atan2(dx);
                let mut angle_diff = angle_to_pheromone - current_angle;

                // Normalize to -PI to PI
                while angle_diff > std::f32::consts::PI {
                    angle_diff -= 2.0 * std::f32::consts::PI;
                }
                while angle_diff < -std::f32::consts::PI {
                    angle_diff += 2.0 * std::f32::consts::PI;
                }

                // Check if within 120-degree cone (60 degrees = PI/3 each side)
                let half_cone = VISION_CONE_ANGLE / 2.0;
                if angle_diff.abs() < half_cone {
                    // Score based on: being ahead + being close + being fresh
                    let age_factor = 1.0 - (pheromone.age / PHEROMONE_DECAY_TIME);
                    let forward_factor = 1.0 - (angle_diff.abs() / half_cone);
                    let distance_factor = 1.0 - (dist / PHEROMONE_DETECTION_RADIUS);

                    // Prioritize: straight ahead > close > fresh
                    let score = forward_factor * 2.0 + distance_factor + age_factor * 0.5;

                    if score > best_score {
                        best_pheromone = Some(pheromone);
                        best_score = score;
                    }
                }
            }
        }

        // If pheromones found in vision cone, steer toward them
        if let Some(pheromone) = best_pheromone {
            let dx = pheromone.x - self.x;
            let dy = pheromone.y - self.y;
            let angle_to_pheromone = dy.atan2(dx);

            let mut angle_diff = angle_to_pheromone - current_angle;

            // Normalize
            while angle_diff > std::f32::consts::PI {
                angle_diff -= 2.0 * std::f32::consts::PI;
            }
            while angle_diff < -std::f32::consts::PI {
                angle_diff += 2.0 * std::f32::consts::PI;
            }

            // Smooth turning toward pheromone
            let attraction = if self.carrying_food { 0.6 } else { 0.4 };
            let turn_amount = (angle_diff * attraction).clamp(-0.5, 0.5);
            let new_angle = current_angle + turn_amount;

            self.velocity_x = new_angle.cos() * ANT_SPEED;
            self.velocity_y = new_angle.sin() * ANT_SPEED;
        } else if self.carrying_food {
            // No pheromones found - if carrying food, head toward home
            let dx = home.x - self.x;
            let dy = home.y - self.y;
            let angle_to_home = dy.atan2(dx);

            let mut angle_diff = angle_to_home - current_angle;

            // Normalize
            while angle_diff > std::f32::consts::PI {
                angle_diff -= 2.0 * std::f32::consts::PI;
            }
            while angle_diff < -std::f32::consts::PI {
                angle_diff += 2.0 * std::f32::consts::PI;
            }

            let turn_amount = angle_diff.clamp(-0.3, 0.3);
            let new_angle = current_angle + turn_amount;

            self.velocity_x = new_angle.cos() * ANT_SPEED;
            self.velocity_y = new_angle.sin() * ANT_SPEED;
        } else {
            // No pheromones and not carrying food - continue forward with slight random exploration
            if rng.gen_bool(0.1) {
                let random_turn = rng.gen_range(-0.3..0.3);
                let new_angle = current_angle + random_turn;
                self.velocity_x = new_angle.cos() * ANT_SPEED;
                self.velocity_y = new_angle.sin() * ANT_SPEED;
            }
            // Otherwise just continue straight ahead (velocity unchanged)
        }
    }

    pub fn draw(&self, show_cones: bool) {
        // Draw vision cone if enabled
        if show_cones {
            let current_angle = self.velocity_y.atan2(self.velocity_x);
            let half_cone = VISION_CONE_ANGLE / 2.0;

            // Create a transparent gray color for the vision cone
            let cone_color = Color::new(0.7, 0.7, 0.7, 0.15);

            // Draw the cone as a triangle
            let cone_length = VISION_RANGE;

            // Calculate the three points of the triangle
            let p1_x = self.x;
            let p1_y = self.y;

            let left_angle = current_angle - half_cone;
            let p2_x = self.x + left_angle.cos() * cone_length;
            let p2_y = self.y + left_angle.sin() * cone_length;

            let right_angle = current_angle + half_cone;
            let p3_x = self.x + right_angle.cos() * cone_length;
            let p3_y = self.y + right_angle.sin() * cone_length;

            // Draw the triangle for the vision cone
            draw_triangle(
                Vec2::new(p1_x, p1_y),
                Vec2::new(p2_x, p2_y),
                Vec2::new(p3_x, p3_y),
                cone_color,
            );
        }

        // Draw two dots representing the ant body
        draw_circle(
            self.x - ANT_DOT_SPACING / 2.0,
            self.y,
            ANT_DOT_RADIUS,
            BLACK,
        );

        draw_circle(
            self.x + ANT_DOT_SPACING / 2.0,
            self.y,
            ANT_DOT_RADIUS,
            BLACK,
        );

        // If carrying food, draw a small yellow dot on top
        if self.carrying_food {
            draw_circle(self.x, self.y - 5.0, 3.0, FOOD_COLOR);
        }
    }

    pub fn try_pickup_food(&mut self, food_items: &mut [Food]) {
        if self.carrying_food {
            return;
        }

        for food in food_items.iter_mut() {
            if !food.collected {
                let dist = ((self.x - food.x).powi(2) + (self.y - food.y).powi(2)).sqrt();
                if dist < 8.0 {
                    food.collected = true;
                    self.carrying_food = true;

                    // IMPORTANT: Reverse direction when picking up food!
                    self.velocity_x = -self.velocity_x;
                    self.velocity_y = -self.velocity_y;
                    break;
                }
            }
        }
    }

    pub fn try_deposit_food(&mut self, home: &mut Home) -> bool {
        if !self.carrying_food {
            return false;
        }

        let dist = ((self.x - home.x).powi(2) + (self.y - home.y).powi(2)).sqrt();
        if dist < 20.0 {
            self.carrying_food = false;
            home.food_collected += 1;
            return true;
        }
        false
    }
}
