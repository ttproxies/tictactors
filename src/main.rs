use std::io;

const BOARD_WIDTH: usize = 3;
const BOARD_HEIGHT: usize = 3;
const ALLOWED_MARKS: &str = "xo";

struct Coords {
    x: usize,
    y: usize,
}

fn main() {
    let player_mark = match std::env::args().nth(1) {
        Some(arg) => arg,
        None => {
            println!("Must provide mark to play as (X or O)");
            return;
        }
    };

    if player_mark.len() != 1 || !ALLOWED_MARKS.contains(player_mark.to_lowercase().as_str()) {
        println!("Invalid mark specified (must be X or O)");
        return;
    }

    let player_mark = player_mark.chars().next().unwrap();

    let mut board = [['-'; 3]; 3];

    println!("Welcome to Tic-Tac-Toe! X moves first. (You're playing as {player_mark}.)");
    print_board(board);

    let player_turn = if player_mark == 'X' { true } else { false };
    loop {
        if player_turn {
            let mut mark_coords = take_coordinate_input();
            board[mark_coords.y][mark_coords.x] = player_mark;
            clear_terminal();
            print_board(board);
        }
    }
}

fn clear_terminal() {
    print!("\x1b[3J");
}

fn print_board(board: [[char; BOARD_WIDTH]; BOARD_HEIGHT]) {
    for i in 0..BOARD_HEIGHT {
        for j in 0..BOARD_WIDTH {
            print!("{} ", board[i][j]);
        }
        println!();
    }
}

fn take_coordinate_input() -> Coords {
    let mut input: String = String::new();

    loop {
        println!("Enter tile coordinates to mark (x y)");
        io::stdin()
            .read_line(&mut input)
            .expect("Should have read line");

        let input_parts: Vec<&str> = input.split(' ').collect();
        if input_parts.len() != 2 {
            continue;
        }

        let coord_x: usize = match input_parts[0].trim().parse::<usize>() {
            Ok(num) => num - 1,
            Err(_) => continue,
        };

        let coord_y: usize = match input_parts[1].trim().parse::<usize>() {
            Ok(num) => num - 1,
            Err(_) => continue,
        };

        if coord_x < BOARD_WIDTH && coord_y < BOARD_HEIGHT {
            println!("sdbsdjk");
            return Coords { x: coord_x, y: coord_y }
        } else { continue; }
    }
}
