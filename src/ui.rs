use macroquad::prelude::*;
use crate::constants::*;

/// Helper function to draw a button and check if it's clicked
pub fn draw_button(x: f32, y: f32, width: f32, height: f32, text: &str, mouse_x: f32, mouse_y: f32, mouse_pressed: bool) -> bool {
    let is_hovered = mouse_x >= x && mouse_x <= x + width && mouse_y >= y && mouse_y <= y + height;

    // Button color based on hover state
    let button_color = if is_hovered {
        Color::new(0.3, 0.3, 0.3, 0.9)
    } else {
        Color::new(0.2, 0.2, 0.2, 0.8)
    };

    // Draw button background
    draw_rectangle(x, y, width, height, button_color);

    // Draw button border
    draw_rectangle_lines(x, y, width, height, 2.0, WHITE);

    // Draw button text
    let font_size = 20.0;
    let text_dim = measure_text(text, None, font_size as u16, 1.0);
    draw_text(
        text,
        x + (width - text_dim.width) / 2.0,
        y + (height + text_dim.height) / 2.0,
        font_size,
        WHITE,
    );

    // Return true if button was clicked
    is_hovered && mouse_pressed
}

pub struct ControlPanel {
    pub show_cones: bool,
}

impl ControlPanel {
    pub fn new() -> Self {
        Self {
            show_cones: true,
        }
    }

    /// Draws the control panel and returns actions based on button clicks
    pub fn draw_and_handle_input(&mut self, width: f32, height: f32, mouse_x: f32, mouse_y: f32, mouse_pressed: bool) -> PanelActions {
        let button_x = width - BUTTON_WIDTH - BUTTON_PADDING;
        let mut button_y = height - (BUTTON_HEIGHT + BUTTON_PADDING) * 4.0 - BUTTON_PADDING;

        let mut actions = PanelActions::default();

        // Button 1: Reset Farm
        if draw_button(button_x, button_y, BUTTON_WIDTH, BUTTON_HEIGHT, "Reset Farm", mouse_x, mouse_y, mouse_pressed) {
            actions.reset_farm = true;
        }
        button_y += BUTTON_HEIGHT + BUTTON_PADDING;

        // Button 2: Toggle Cones
        let cone_text = if self.show_cones { "Hide Cones" } else { "Show Cones" };
        if draw_button(button_x, button_y, BUTTON_WIDTH, BUTTON_HEIGHT, cone_text, mouse_x, mouse_y, mouse_pressed) {
            self.show_cones = !self.show_cones;
        }
        button_y += BUTTON_HEIGHT + BUTTON_PADDING;

        // Button 3: Spawn More Ants
        if draw_button(button_x, button_y, BUTTON_WIDTH, BUTTON_HEIGHT, "Spawn 5 Ants", mouse_x, mouse_y, mouse_pressed) {
            actions.spawn_ants = true;
        }
        button_y += BUTTON_HEIGHT + BUTTON_PADDING;

        // Button 4: Spawn More Food
        if draw_button(button_x, button_y, BUTTON_WIDTH, BUTTON_HEIGHT, "Spawn 10 Food", mouse_x, mouse_y, mouse_pressed) {
            actions.spawn_food = true;
        }

        actions
    }
}

#[derive(Default)]
pub struct PanelActions {
    pub reset_farm: bool,
    pub spawn_ants: bool,
    pub spawn_food: bool,
}
