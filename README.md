# Ant Farm Simulation

A real-time ant colony simulation built in Rust using the Macroquad game framework. This project explores emergent behavior and swarm intelligence by simulating how ants forage for food using pheromone-based communication.

![ant-farm](image.png)

## About This Project

This simulation was developed as a learning exercise to understand both Rust programming and the fascinating behavior of ant colonies. The goal was to recreate realistic ant foraging behavior using simple rules that lead to complex emergent patterns.

### What Makes This Interesting

Real ants use pheromone trails to communicate with their colony. When an ant finds food, it leaves a chemical trail back to the nest. Other ants can detect and follow these trails, creating efficient pathways between the nest and food sources. This project implements a simplified version of this behavior to observe how individual simple rules create sophisticated colony-level organization.

## How It Works

### Core Mechanics

The simulation implements three key aspects of ant behavior:

**Vision Cone System**: Each ant has a 120-degree forward-facing vision cone. Ants can only detect pheromones and food within this cone, preventing them from following trails backwards and creating circular patterns.

**Pheromone Communication**: Ants leave three types of pheromone trails:

- Yellow pheromones: Left while exploring, marking the path from home
- Green pheromones: Left while carrying food, marking the path to food sources
- Red pheromones: Left when hitting dead ends to discourage others from that path

All pheromones decay over time to prevent old trails from interfering with current foraging.

**Navigation Priority**: Ants follow a hierarchy when making movement decisions:

1. If food is visible in the vision cone, move directly toward it
2. If relevant pheromones are detected, follow the strongest trail ahead
3. If carrying food and no trails are found, navigate toward home
4. Otherwise, continue forward with occasional random exploration

### Technical Implementation

The simulation is structured into logical modules:

**constants.rs**: Defines all game parameters including ant speed, vision range, pheromone decay rates, and colors. This centralized configuration makes it easy to experiment with different simulation parameters.

**terrain.rs**: Generates a procedural tunnel system using snake-like path generation. The main tunnel spans from left to right with branch tunnels connecting at random points, creating a complex underground network.

**entities.rs**: Contains all simulation entities:

- Ants with vision cone scanning, pheromone following, and pathfinding logic
- Pheromones with age-based decay and visual rendering
- Food items that ants collect and transport
- Home base where ants deposit collected food

**ui.rs**: Provides interactive controls for manipulating the simulation including reset, spawning additional ants or food, and toggling vision cone visualization.

**main.rs**: Orchestrates the simulation loop, handling entity updates, collision detection, and rendering.

## Running the Simulation

### Prerequisites

- Rust toolchain (install from rust-lang.org)
- Cargo package manager (included with Rust)

### Building and Running

```bash
# Clone or navigate to the project directory
cd rust

# Build the project
cargo build --release

# Run the simulation
cargo run --release
```

The release build is recommended for smooth performance as it applies optimizations that significantly improve frame rate.

## Interactive Controls

The simulation includes a control panel in the bottom right corner:

- **Reset Farm**: Regenerates the entire simulation with new terrain, fresh ants, and new food placements
- **Hide/Show Cones**: Toggles visualization of ant vision cones to see what each ant can detect
- **Spawn 5 Ants**: Adds five new ants to the simulation near the home base
- **Spawn 10 Food**: Adds ten new food items on the right side of the map

## Testing and Observations

During development, several interesting behaviors emerged:

**Initial Circular Following Problem**: Early versions had ants following pheromone trails in circles because they could detect trails behind them. This was solved by implementing forward-only vision cones.

**Food Priority System**: Ants needed to prioritize visible food over pheromone trails to efficiently collect nearby resources. The final implementation gives food detection the highest priority with a strong attraction factor.

**Pheromone Decay Balance**: Finding the right decay time was critical. Too fast and trails disappeared before other ants could use them. Too slow and old trails interfered with current foraging. The current setting of 1200 frames (20 seconds at 60fps) provides good balance.

**Direction Reversal on Pickup**: When an ant picks up food, it reverses direction 180 degrees. This simple rule causes ants to naturally backtrack on their exploration trail, leading them home efficiently.

## Project Structure

```
src/
├── main.rs          # Main game loop and initialization
├── constants.rs     # Configuration parameters
├── terrain.rs       # Tunnel generation and collision
├── entities.rs      # Ant AI and entity behavior
└── ui.rs           # User interface controls
```

## Learning Outcomes

This project provided hands-on experience with:

- Rust module system and code organization
- Game loop architecture and frame-based simulation
- Emergent behavior from simple rules
- Vector mathematics for angle calculations and movement
- Spatial partitioning and collision detection
- Real-time graphics rendering with Macroquad
- Interactive parameter tuning and experimentation

## Future Enhancements

Potential areas for expansion:

- Multiple colonies competing for resources
- Ant health and energy systems requiring regular food consumption
- Predators or environmental hazards
- Queen ant mechanics and colony growth
- Trail strength based on traffic (more ants strengthen trails)
- Different ant roles (scouts, workers, soldiers)
- 3D visualization of tunnel networks

## Dependencies

- **macroquad 0.4**: Simple and easy-to-use game framework for 2D graphics
- **rand 0.8**: Random number generation for procedural content and ant behavior

## License

This is an educational project developed for learning purposes. Feel free to use, modify, and experiment with the code.
