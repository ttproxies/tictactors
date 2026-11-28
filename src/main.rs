use std::io::{self, Write};

const BOARD_WIDTH: usize = 3;
const BOARD_HEIGHT: usize = 3;
const ALLOWED_MARKS: &str = "xo";
const EMPTY_CELL: char = '-';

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

    let mut board = [[EMPTY_CELL; 3]; 3];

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

        let mut mark_coords: Coords;

        if player_turn {
            // Have the user mark a cell and make sure that place has not already been marked
            mark_coords = loop {
                let move_coords = take_player_move();
                if is_move_valid(&board, &move_coords) { break move_coords } else {
                    println!("That cell is already marked! Please pick a different one.");
                }
            };

            player_turn = false;
        } else {
            mark_coords = loop {
                let move_coords = generate_computer_move(&board, computer_mark);
                if is_move_valid(&board, &move_coords) { break move_coords } else {
                    println!("That cell is already marked! Please pick a different one.");
                }
            };

            player_turn = true;
        }

        // Mark cell
        board[mark_coords.y][mark_coords.x] = turn_mark;
        clear_terminal();
        print_board(board);

        if check_board_win(turn_mark, &board) {
            println!("{turn_mark} has three in a row! They have won the round.");
            return;
        }

        if check_board_filled(&board) {
            println!("The board is full! It's a draw.");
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

fn take_player_move() -> Coords {
    let mut input: String = String::new();

    loop {
        print!("Enter tile coordinates to mark (x y): ");
        let _ = io::stdout().flush();
        io::stdin()
            .read_line(&mut input)
            .expect("Should have read line");

        let input_parts: Vec<&str> = input.split(' ').collect();
        if input_parts.len() != 2 {
            input = String::new();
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
            println!("éarge numerber");
            return Coords {
                x: coord_x,
                y: coord_y,
            };
        } else {
            println!("Coordinates must not be out of bounds!");
            continue;
        }
    }
}

fn generate_computer_move(board: &[[char; BOARD_WIDTH]; BOARD_HEIGHT], computer_mark: char) -> Coords {
    Coords { x: rand::random_range(0..BOARD_WIDTH), y: rand::random_range(0..BOARD_HEIGHT)}
}

fn is_move_valid(board: &[[char; BOARD_WIDTH]; BOARD_HEIGHT], mark_coords: &Coords) -> bool {
    return board[mark_coords.y][mark_coords.x] == EMPTY_CELL
}

fn check_board_win(mark: char, board: &[[char; BOARD_WIDTH]; BOARD_HEIGHT]) -> bool {
    // Check verticals
    let full_col = (0..BOARD_WIDTH).any(|x| (0..BOARD_HEIGHT).all(|y| board[y][x] == mark));

    // Check horizontals
    let full_row = board
        .iter()
        .any(|row| (0..BOARD_WIDTH).all(|x| row[x] == mark));

    // Check diagonals
    let full_diag = (0..BOARD_WIDTH).all(|d| board[d][d] == mark)
        || (0..BOARD_WIDTH).all(|d| board[d][BOARD_WIDTH - 1 - d] == mark);

    full_col || full_row || full_diag
}

fn check_board_filled(board: &[[char; BOARD_WIDTH]; BOARD_HEIGHT]) -> bool {
    (0..BOARD_HEIGHT).all(|y| (0..BOARD_WIDTH).all(|x| board[y][x] != EMPTY_CELL))
}
