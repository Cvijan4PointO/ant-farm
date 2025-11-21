mod constants;
mod entities;
mod terrain;
mod ui;

use macroquad::prelude::*;
use ::rand::Rng;
use constants::*;
use entities::*;
use terrain::Terrain;
use ui::ControlPanel;

/// Initialize a new simulation with terrain, home, food, ants, and pheromones
fn init_simulation(rng: &mut ::rand::rngs::ThreadRng) -> (Terrain, Home, Vec<Food>, Vec<Ant>, Vec<Pheromone>) {
    let width = screen_width();
    let height = screen_height();

    // Generate terrain with tunnels
    let terrain = Terrain::new(width, height);

    // Create home at the left side - find a valid position inside a tunnel
    let (home_x, home_y) = loop {
        let test_x = rng.gen_range(80.0..150.0); // Left side of screen
        let test_y = rng.gen_range(height * 0.3..height * 0.7); // Middle height
        if terrain.is_in_tunnel(test_x, test_y) {
            break (test_x, test_y);
        }
    };
    let home = Home::new(home_x, home_y);

    // Create food items grouped at the RIGHT side (opposite from home)
    let mut food_items: Vec<Food> = Vec::new();
    for _ in 0..NUM_FOOD {
        let (x, y) = loop {
            let test_x = rng.gen_range(width * 0.7..width - 80.0);
            let test_y = rng.gen_range(height * 0.3..height * 0.7);
            if terrain.is_in_tunnel(test_x, test_y) {
                break (test_x, test_y);
            }
        };
        food_items.push(Food::new(x, y));
    }

    // Initialize ants near home in valid tunnel positions
    let mut ants: Vec<Ant> = Vec::new();
    for id in 0..NUM_ANTS {
        let mut ant = Ant::new(id, &terrain, width, height);

        // Find a valid spawn position near home (within 50 pixel radius)
        let (spawn_x, spawn_y) = loop {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let distance = rng.gen_range(5.0..50.0);
            let test_x = home.x + angle.cos() * distance;
            let test_y = home.y + angle.sin() * distance;

            if terrain.is_in_tunnel(test_x, test_y) {
                break (test_x, test_y);
            }
        };

        ant.x = spawn_x;
        ant.y = spawn_y;
        ants.push(ant);
    }

    let pheromones: Vec<Pheromone> = Vec::new();

    (terrain, home, food_items, ants, pheromones)
}

/// Spawn new ants near the home
fn spawn_ants(ants: &mut Vec<Ant>, terrain: &Terrain, home: &Home, count: usize, rng: &mut ::rand::rngs::ThreadRng) {
    let new_ant_id = ants.len();
    let width = screen_width();
    let height = screen_height();

    for i in 0..count {
        let mut ant = Ant::new(new_ant_id + i, terrain, width, height);

        // Find a valid spawn position near home (within 50 pixel radius)
        let (spawn_x, spawn_y) = loop {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let distance = rng.gen_range(5.0..50.0);
            let test_x = home.x + angle.cos() * distance;
            let test_y = home.y + angle.sin() * distance;

            if terrain.is_in_tunnel(test_x, test_y) {
                break (test_x, test_y);
            }
        };

        ant.x = spawn_x;
        ant.y = spawn_y;
        ants.push(ant);
    }
}

/// Spawn new food items on the right side
fn spawn_food(food_items: &mut Vec<Food>, terrain: &Terrain, count: usize, rng: &mut ::rand::rngs::ThreadRng) {
    let width = screen_width();
    let height = screen_height();

    for _ in 0..count {
        let (x, y) = loop {
            let test_x = rng.gen_range(width * 0.7..width - 80.0);
            let test_y = rng.gen_range(height * 0.3..height * 0.7);
            if terrain.is_in_tunnel(test_x, test_y) {
                break (test_x, test_y);
            }
        };
        food_items.push(Food::new(x, y));
    }
}

#[macroquad::main("Ant Farm")]
async fn main() {
    let mut rng = ::rand::thread_rng();
    let mut control_panel = ControlPanel::new();

    // Initialize simulation
    let (terrain, mut home, mut food_items, mut ants, mut pheromones) = init_simulation(&mut rng);

    loop {
        let width = screen_width();
        let height = screen_height();

        // Get mouse input
        let mouse_pos = mouse_position();
        let mouse_x = mouse_pos.0;
        let mouse_y = mouse_pos.1;
        let mouse_pressed = is_mouse_button_pressed(MouseButton::Left);

        // Draw terrain
        terrain.draw();

        // Draw pheromones
        for pheromone in &pheromones {
            pheromone.draw();
        }

        // Draw food
        for food in &food_items {
            food.draw();
        }

        // Draw home
        home.draw();

        // Update and draw all ants
        let ants_snapshot = ants.clone();

        for ant in &mut ants {
            ant.try_pickup_food(&mut food_items);
            ant.try_deposit_food(&mut home);

            if let Some(pheromone) = ant.update(&terrain, &home, &food_items, &pheromones, &ants_snapshot, width, height) {
                pheromones.push(pheromone);
            }

            ant.draw(control_panel.show_cones);
        }

        // Update pheromones (age them)
        for pheromone in &mut pheromones {
            pheromone.update();
        }

        // Remove expired pheromones
        pheromones.retain(|p| !p.is_expired());

        // Draw UI controls and handle actions
        let actions = control_panel.draw_and_handle_input(width, height, mouse_x, mouse_y, mouse_pressed);

        if actions.reset_farm {
            let result = init_simulation(&mut rng);
            home = result.1;
            food_items = result.2;
            ants = result.3;
            pheromones = result.4;
        }

        if actions.spawn_ants {
            spawn_ants(&mut ants, &terrain, &home, 5, &mut rng);
        }

        if actions.spawn_food {
            spawn_food(&mut food_items, &terrain, 10, &mut rng);
        }

        next_frame().await
    }
}
