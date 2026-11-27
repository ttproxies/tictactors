use std::io::{self, Write};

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
    let computer_mark = if player_mark == 'X' { 'O' } else { 'X' };

    let mut board = [['-'; 3]; 3];

    clear_terminal();
    println!("Welcome to Tic-Tac-Toe! X moves first. (You're playing as {player_mark}.)");
    print_board(board);

    let mut player_turn = if player_mark == 'X' { true } else { false };
    loop {
        let turn_mark = if player_turn {
            player_mark
        } else {
            computer_mark
        };

        if player_turn {
            // Have the user mark a cell and make sure that place has not already been marked
            let mark_coords: Coords = loop {
                let input_coords = take_coordinate_input();
                if board[input_coords.y][input_coords.x] == '-' {
                    break input_coords;
                } else {
                    println!("That cell is already marked! Please pick a different one.");
                }
            };

            // Mark cell
            board[mark_coords.y][mark_coords.x] = player_mark;
            clear_terminal();
            print_board(board);

            player_turn = false;
        } else {
            player_turn = true;
        }

        let win = check_board_win(turn_mark, &board);
        if win {
            println!("{turn_mark} has three in a row! They have won the round.");
            return;
        }
    }
}

fn clear_terminal() {
    clearscreen::clear().unwrap();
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
        print!("Enter tile coordinates to mark (x y): ");
        let _ = io::stdout().flush();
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
            return Coords {
                x: coord_x,
                y: coord_y,
            };
        } else {
            continue;
        }
    }
}

fn check_board_win(mark: char, board: &[[char; BOARD_WIDTH]; BOARD_HEIGHT]) -> bool {
    // Check verticals
    for x in 0..BOARD_WIDTH {
        let mut full_column = true;
        for y in 0..BOARD_HEIGHT {
            if board[y][x] != mark {
                full_column = false;
                break;
            }
        }

        if full_column {
            return true;
        }
    }

    // Check horizontals
    for y in 0..BOARD_HEIGHT {
        let mut full_row = true;
        for x in 0..BOARD_WIDTH {
            if board[y][x] != mark {
                full_row = false;
                break;
            }
        }

        if full_row {
            return true;
        }
    }

    // Check diagonals
    let mut full_left_diag = true;
    for d in 0..BOARD_WIDTH {
        if board[d][d] != mark {
            full_left_diag = false;
            break;
        }
    }

    if full_left_diag {
        return true;
    }

    let mut full_right_diag = true;
    for d in 0..BOARD_WIDTH {
        if board[d][BOARD_WIDTH - 1 - d] != mark {
            full_right_diag = false;
            break;
        }
    }

    if full_right_diag {
        return true;
    }

    false
}
