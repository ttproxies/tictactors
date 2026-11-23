const BOARD_WIDTH: usize = 3;
const BOARD_HEIGHT: usize = 3;
const ALLOWED_MARKS: &str = "XO";

fn print_board(board: [[char; BOARD_WIDTH]; BOARD_HEIGHT]) {
    for i in 0..BOARD_HEIGHT {
        for j in 0..BOARD_WIDTH {
            print!("{} ", board[i][j]);
        }
        println!();
    }
}

fn main() {
    let human_mark = match std::env::args().nth(1) {
        Some(arg) => arg,
        None => return
    };

    if human_mark.len() != 1 || !ALLOWED_MARKS.contains(human_mark.to_lowercase().as_str()) {
        println!("Invalid mark specified (must be X or O)");
        return;
    }

    let human_mark = human_mark.chars().next().unwrap();

    let mut board = [['-'; 3]; 3];

    println!("Welcome to Tic-Tac-Toe! X Moves first.");
    print_board(board);

    let player_turn = if human_mark == 'X' { true } else { false };
    loop {
        
    }
}
