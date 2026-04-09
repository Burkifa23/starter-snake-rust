// Welcome to
// __________         __    __  .__                               __
// \______   \_____ _/  |__/  |_|  |   ____   ______ ____ _____  |  | __ ____
//  |    |  _/\__  \\   __\   __\  | _/ __ \ /  ___//    \\__  \ |  |/ // __ \
//  |    |   \ / __ \|  |  |  | |  |_\  ___/ \___ \|   |  \/ __ \|    <\  ___/
//  |________/(______/__|  |__| |____/\_____>______>___|__(______/__|__\\_____>
//
// This file can be a nice home for your Battlesnake logic and helper functions.
//
// To get you started we've included code to prevent your Battlesnake from moving backwards.
// For more info see docs.battlesnake.com

use log::info;
use rand::seq::IndexedRandom;
use serde_json::{json, Value};

use std::collections::{HashMap, HashSet, VecDeque};
use crate::{Battlesnake, Board, Coord, Game};

// info is called when you create your Battlesnake on play.battlesnake.com
// and controls your Battlesnake's appearance
// TIP: If you open your Battlesnake URL in a browser you should see this data
pub fn info() -> Value {
    info!("INFO");

    json!({
        "apiversion": "1",
        "author": "", // TODO: Your Battlesnake Username
        "color": "#888888", // TODO: Choose color
        "head": "default", // TODO: Choose head
        "tail": "default", // TODO: Choose tail
    })
}

// start is called when your Battlesnake begins a game
pub fn start(_game: &Game, _turn: &i32, _board: &Board, _you: &Battlesnake) {
    info!("GAME START");
}

// end is called when your Battlesnake finishes a game
pub fn end(_game: &Game, _turn: &i32, _board: &Board, _you: &Battlesnake) {
    info!("GAME OVER");
}

// move is called on every turn and returns your next move
// Valid moves are "up", "down", "left", or "right"
// See https://docs.battlesnake.com/api/example-move for available data
pub fn get_move(_game: &Game, turn: &i32, board: &Board, you: &Battlesnake) -> Value {
    let mut is_move_safe: HashMap<_, _> = vec![
        ("up", true),
        ("down", true),
        ("left", true),
        ("right", true),
    ]
    .into_iter()
    .collect();

    // We've included code to prevent your Battlesnake from moving backwards
    let my_head = &you.body[0]; // Coordinates of your head
    let my_neck = &you.body[1]; // Coordinates of your "neck"

    if my_neck.x < my_head.x {
        // Neck is left of head, don't move left
        is_move_safe.insert("left", false);
    } else if my_neck.x > my_head.x {
        // Neck is right of head, don't move right
        is_move_safe.insert("right", false);
    } else if my_neck.y < my_head.y {
        // Neck is below head, don't move down
        is_move_safe.insert("down", false);
    } else if my_neck.y > my_head.y {
        // Neck is above head, don't move up
        is_move_safe.insert("up", false);
    }

    // TODO: Step 1 - Prevent Battlesnake from moving out of bounds
    let board_width = board.width;
    let board_height = board.height as i32; // Cast to i32 to match your Coord struct

    // The snake is on the left edge
    if my_head.x == 0 {
        is_move_safe.insert("left", false);
    }
    // The snake is on the right edge
    if my_head.x == board_width - 1 {
        is_move_safe.insert("right", false);
    }
    // The snake is on the bottom edge
    if my_head.y == 0 {
        is_move_safe.insert("down", false);
    }
    // The snake is on the top edge
    if my_head.y == board_height - 1 {
        is_move_safe.insert("up", false);
    }

    // TODO: Step 2 - Prevent Battlesnake from colliding with itself
    let my_body = &you.body;

    // Loop through every coordinate in your snake's body
    for body_part in my_body {
        // Is there a body part immediately to the left of the head?
        if body_part.x == my_head.x - 1 && body_part.y == my_head.y {
            is_move_safe.insert("left", false);
        }
        // Is there a body part immediately to the right of the head?
        if body_part.x == my_head.x + 1 && body_part.y == my_head.y {
            is_move_safe.insert("right", false);
        }
        // Is there a body part immediately below the head?
        if body_part.x == my_head.x && body_part.y == my_head.y - 1 {
            is_move_safe.insert("down", false);
        }
        // Is there a body part immediately above the head?
        if body_part.x == my_head.x && body_part.y == my_head.y + 1 {
            is_move_safe.insert("up", false);
        }
    }

    // TODO: Step 3 - Prevent your Battlesnake from colliding with other Battlesnakes
    let opponents = &board.snakes;

    // Loop through every snake on the board
    for opponent in opponents {
        // Loop through every body part of this specific opponent
        for body_part in &opponent.body {
            // Is this body part immediately to the left of our head?
            if body_part.x == my_head.x - 1 && body_part.y == my_head.y {
                is_move_safe.insert("left", false);
            }
            // Is this body part immediately to the right of our head?
            if body_part.x == my_head.x + 1 && body_part.y == my_head.y {
                is_move_safe.insert("right", false);
            }
            // Is this body part immediately below our head?
            if body_part.x == my_head.x && body_part.y == my_head.y - 1 {
                is_move_safe.insert("down", false);
            }
            // Is this body part immediately above our head?
            if body_part.x == my_head.x && body_part.y == my_head.y + 1 {
                is_move_safe.insert("up", false);
            }
        }
    }

    // --- SUPER SNAKE: Head-to-Head Danger Zones ---
    // Identify squares that larger or equal snakes could move into next turn.
    for opponent in opponents {
        // Skip ourselves
        if opponent.id == you.id {
            continue;
        }

        let opp_head = &opponent.head;
        
        // The 4 squares the opponent could potentially move into next
        let opp_next_moves = vec![
            (opp_head.x + 1, opp_head.y),
            (opp_head.x - 1, opp_head.y),
            (opp_head.x, opp_head.y + 1),
            (opp_head.x, opp_head.y - 1),
        ];

        // If they can kill us, treat their potential next moves as solid walls
        if opponent.length >= you.length {
            for (nx, ny) in opp_next_moves {
                if my_head.x + 1 == nx && my_head.y == ny { is_move_safe.insert("right", false); }
                if my_head.x - 1 == nx && my_head.y == ny { is_move_safe.insert("left", false); }
                if my_head.x == nx && my_head.y + 1 == ny { is_move_safe.insert("up", false); }
                if my_head.x == nx && my_head.y - 1 == ny { is_move_safe.insert("down", false); }
            }
        }
    }

    

    // Are there any safe moves left?
    let mut safe_moves = is_move_safe
        .into_iter()
        .filter(|&(_, v)| v)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();

    // TODO: Advanced Survival - Flood Fill
    // Grab the initial count BEFORE we start mutating the list
    let initial_safe_count = safe_moves.len();

    safe_moves.retain(|&move_dir| {
        let (next_x, next_y) = match move_dir {
            "up" => (my_head.x, my_head.y + 1),
            "down" => (my_head.x, my_head.y - 1),
            "left" => (my_head.x - 1, my_head.y),
            "right" => (my_head.x + 1, my_head.y),
            _ => (my_head.x, my_head.y),
        };

        let available_space = evaluate_space(next_x, next_y, board);
        
        // Keep the move ONLY if it provides more space than our current length
        // (Or if it's our only option left, we'll take our chances!)
        available_space >= you.length || initial_safe_count == 1
    });

    // Default to a random safe move
    // We use unwrap_or(&"up") just in case there are 0 safe moves left, so the server doesn't crash!
    let mut chosen = *safe_moves.choose(&mut rand::rng()).unwrap_or(&"up");

    // TODO: Step 4 - Move towards food instead of random
    // --- SUPER SNAKE: Dynamic Targeting ---
    let mut target_move = None;

    // STRATEGY 1: Are we smaller than other snakes, or hungry? Hunt Food!
    let mut is_biggest = true;
    for opponent in opponents {
        if opponent.id != you.id && opponent.length >= you.length {
            is_biggest = false;
        }
    }

    if !is_biggest || you.health < 40 {
        // Find the absolute closest food by REAL path distance, not Manhattan
        for f in &board.food {
            if let Some(best_move) = find_path_to_target(my_head, f.x, f.y, board, &safe_moves) {
                target_move = Some(best_move);
                break; // Go to the first reachable food we find
            }
        }
    } else {
        // STRATEGY 2: We are the apex predator. Hunt smaller snakes!
        for opponent in opponents {
            if opponent.id != you.id && opponent.length < you.length {
                // Pathfind directly to their head to cut them off
                if let Some(best_move) = find_path_to_target(my_head, opponent.head.x, opponent.head.y, board, &safe_moves) {
                    target_move = Some(best_move);
                    break; 
                }
            }
        }
    }

    // Apply our calculated strategy, or default to a safe move if no targets are reachable
    if let Some(winning_move) = target_move {
        chosen = winning_move;
    }

    info!("MOVE {}: {}", turn, chosen);
    json!({ "move": chosen })
}

// Helper function to evaluate how much open space is accessible from a specific coordinate
fn evaluate_space(start_x: i32, start_y: i32, board: &Board) -> i32 {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    // 1. Build a quick lookup of all obstacles (snakes)
    let mut obstacles = HashSet::new();
    for snake in &board.snakes {
        for body_part in &snake.body {
            obstacles.insert((body_part.x, body_part.y));
        }
    }

    // 2. Start the flood fill from our chosen coordinate
    queue.push_back((start_x, start_y));
    visited.insert((start_x, start_y));

    let mut space = 0;

    // 3. Keep expanding outward until we hit walls or snakes
    while let Some((x, y)) = queue.pop_front() {
        space += 1;

        // Check all 4 adjacent directions
        let neighbors = vec![
            (x + 1, y), // Right
            (x - 1, y), // Left
            (x, y + 1), // Up
            (x, y - 1), // Down
        ];

        for (nx, ny) in neighbors {
            // Is it out of bounds?
            if nx >= 0 && nx < board.width && ny >= 0 && ny < board.height as i32 {
                // Is it an obstacle or already visited?
                if !obstacles.contains(&(nx, ny)) && !visited.contains(&(nx, ny)) {
                    visited.insert((nx, ny));
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    space
}

// Helper function to find the exact first move required to navigate around obstacles to a target
fn find_path_to_target(my_head: &Coord, target_x: i32, target_y: i32, board: &Board, safe_moves: &[&'static str]) -> Option<&'static str> {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    // 1. Map all obstacles (Snake bodies)
    let mut obstacles = HashSet::new();
    for snake in &board.snakes {
        for part in &snake.body {
            obstacles.insert((part.x, part.y));
        }
    }

    // 2. Prime the queue with our immediate safe moves
    // By tracking the 'initial_direction', whichever path hits the target first
    // will hand us the exact move we need to make right now to start that path.
    for &direction in safe_moves {
        let (nx, ny) = match direction {
            "up" => (my_head.x, my_head.y + 1),
            "down" => (my_head.x, my_head.y - 1),
            "left" => (my_head.x - 1, my_head.y),
            "right" => (my_head.x + 1, my_head.y),
            _ => (my_head.x, my_head.y),
        };
        
        if !obstacles.contains(&(nx, ny)) {
            queue.push_back((nx, ny, direction));
            visited.insert((nx, ny));
        }
    }

    // 3. Explore the board like a maze
    while let Some((x, y, initial_direction)) = queue.pop_front() {
        // Target found! Return the move that started this successful path.
        if x == target_x && y == target_y {
            return Some(initial_direction);
        }

        // Check 4 neighbors
        let neighbors = vec![(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];

        for (nx, ny) in neighbors {
            if nx >= 0 && nx < board.width && ny >= 0 && ny < board.height as i32 {
                if !obstacles.contains(&(nx, ny)) && !visited.contains(&(nx, ny)) {
                    visited.insert((nx, ny));
                    queue.push_back((nx, ny, initial_direction));
                }
            }
        }
    }
    
    // No path found (blocked off)
    None 
}