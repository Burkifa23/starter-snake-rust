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
use std::collections::HashMap;

use crate::{Battlesnake, Board, Game};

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
pub fn get_move(_game: &Game, turn: &i32, _board: &Board, you: &Battlesnake) -> Value {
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

    // Are there any safe moves left?
    let safe_moves = is_move_safe
        .into_iter()
        .filter(|&(_, v)| v)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();

    // Choose a random move from the safe ones
    let chosen = safe_moves.choose(&mut rand::rng()).unwrap();

    // Are there any safe moves left?
    let safe_moves = is_move_safe
        .into_iter()
        .filter(|&(_, v)| v)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();

    // Default to a random safe move
    // We use unwrap_or(&"up") just in case there are 0 safe moves left, so the server doesn't crash!
    let mut chosen = safe_moves.choose(&mut rand::rng()).unwrap_or(&"up");

    // TODO: Step 4 - Move towards food instead of random
    let food = &board.food;

    if !food.is_empty() && !safe_moves.is_empty() {
        // 1. Find the closest food using Manhattan distance
        let mut closest_food = &food[0];
        let mut min_distance = i32::MAX;

        for f in food {
            let distance = (my_head.x - f.x).abs() + (my_head.y - f.y).abs();
            if distance < min_distance {
                min_distance = distance;
                closest_food = f;
            }
        }

        // 2. Determine which safe moves take us closer to that specific food
        let mut moves_towards_food = Vec::new();

        if closest_food.x < my_head.x && safe_moves.contains(&"left") {
            moves_towards_food.push("left");
        } else if closest_food.x > my_head.x && safe_moves.contains(&"right") {
            moves_towards_food.push("right");
        }

        if closest_food.y < my_head.y && safe_moves.contains(&"down") {
            moves_towards_food.push("down");
        } else if closest_food.y > my_head.y && safe_moves.contains(&"up") {
            moves_towards_food.push("up");
        }

        // 3. If we found safe moves towards food, pick one randomly from that smaller list
        if !moves_towards_food.is_empty() {
            chosen = moves_towards_food.choose(&mut rand::rng()).unwrap();
        }
    }

    info!("MOVE {}: {}", turn, chosen);
    json!({ "move": chosen })
}

    info!("MOVE {}: {}", turn, chosen);
    json!({ "move": chosen })
}
