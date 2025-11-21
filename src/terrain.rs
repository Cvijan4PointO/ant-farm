use macroquad::prelude::*;
use ::rand::Rng;
use crate::constants::*;

#[derive(Clone)]
pub struct TunnelSegment {
    pub x: f32,
    pub y: f32,
}

pub struct Terrain {
    tunnels: Vec<Vec<TunnelSegment>>,
}

impl Terrain {
    pub fn new(screen_width: f32, screen_height: f32) -> Self {
        let mut rng = ::rand::thread_rng();
        let mut tunnels = Vec::new();

        // Create main horizontal tunnel that spans the screen
        let main_tunnel = Self::create_main_tunnel(screen_width, screen_height, &mut rng);
        tunnels.push(main_tunnel);

        // Create branch tunnels that connect to the main tunnel
        for _ in 0..NUM_TUNNELS - 1 {
            let mut tunnel = Vec::new();

            // Start near a random point on an existing tunnel
            let prev_tunnel_idx = rng.gen_range(0..tunnels.len());
            let prev_tunnel: &Vec<TunnelSegment> = &tunnels[prev_tunnel_idx];
            let segment_idx = rng.gen_range(0..prev_tunnel.len());
            let connection_point = &prev_tunnel[segment_idx];

            // Branch off from the connection point
            let mut x = connection_point.x;
            let mut y = connection_point.y;

            // Random direction (bias towards up/down for variety)
            let mut angle = if rng.gen_bool(0.5) {
                rng.gen_range(-1.5..1.5) // More vertical
            } else {
                rng.gen_range(0.0..std::f32::consts::TAU) // Any direction
            };

            // Generate snake-like branch tunnel
            let num_segments = rng.gen_range(5..12);

            for _ in 0..num_segments {
                tunnel.push(TunnelSegment { x, y });

                // Move in current direction
                x += angle.cos() * TUNNEL_SEGMENT_LENGTH;
                y += angle.sin() * TUNNEL_SEGMENT_LENGTH;

                // Keep within bounds
                x = x.clamp(TUNNEL_WIDTH, screen_width - TUNNEL_WIDTH);
                y = y.clamp(TUNNEL_WIDTH, screen_height - TUNNEL_WIDTH);

                // Randomly change direction
                angle += rng.gen_range(-0.7..0.7);
            }

            tunnels.push(tunnel);
        }

        Self { tunnels }
    }

    fn create_main_tunnel(screen_width: f32, screen_height: f32, rng: &mut impl ::rand::Rng) -> Vec<TunnelSegment> {
        let mut tunnel = Vec::new();

        // Start from left side
        let mut x = TUNNEL_WIDTH * 2.0;
        let mut y = rng.gen_range(screen_height * 0.3..screen_height * 0.7);

        // Direction generally towards the right, but can vary
        let mut angle: f32 = rng.gen_range(-0.3..0.3);

        // Keep going until we reach the right side
        while x < screen_width - TUNNEL_WIDTH * 2.0 {
            tunnel.push(TunnelSegment { x, y });

            // Move in current direction
            x += angle.cos() * TUNNEL_SEGMENT_LENGTH;
            y += angle.sin() * TUNNEL_SEGMENT_LENGTH;

            // Keep y within bounds
            y = y.clamp(TUNNEL_WIDTH * 2.0, screen_height - TUNNEL_WIDTH * 2.0);

            // Slightly adjust angle, but keep generally moving right
            angle += rng.gen_range(-0.4..0.4);
            angle = angle.clamp(-0.8, 0.8); // Don't turn too far back

            // Make sure we're still making progress to the right
            if angle.cos() < 0.3 {
                angle = rng.gen_range(-0.3..0.3);
            }
        }

        // Add final segment at the right edge
        tunnel.push(TunnelSegment {
            x: screen_width - TUNNEL_WIDTH * 2.0,
            y
        });

        tunnel
    }

    pub fn is_in_tunnel(&self, x: f32, y: f32) -> bool {
        for tunnel in &self.tunnels {
            for segment in tunnel {
                let dx = x - segment.x;
                let dy = y - segment.y;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance < TUNNEL_WIDTH {
                    return true;
                }
            }
        }
        false
    }

    pub fn draw(&self) {
        // Draw clay background
        clear_background(CLAY_COLOR);

        // Draw tunnels
        for tunnel in &self.tunnels {
            for i in 0..tunnel.len() {
                let segment = &tunnel[i];

                // Draw circle for this segment
                draw_circle(segment.x, segment.y, TUNNEL_WIDTH, TUNNEL_COLOR);

                // Connect to next segment with a line
                if i < tunnel.len() - 1 {
                    let next = &tunnel[i + 1];
                    draw_line(
                        segment.x,
                        segment.y,
                        next.x,
                        next.y,
                        TUNNEL_WIDTH * 2.0,
                        TUNNEL_COLOR,
                    );
                }
            }
        }
    }
}
