use std::{
    fmt,
    io::{Write, stdin, stdout},
    process::exit,
    time::UNIX_EPOCH,
};

fn main() {
    let mut board = Board::new();

    loop {
        println!("{board}");

        let chosen_move = match board.turn {
            t @ Symbol::X => {
                println!("It's your turn({t})..");
                board.get_move()
            }
            t @ Symbol::O => {
                println!("It's CPU's turn({t})..");
                minimax(&board)
            }
        };

        if let Err(error) = board.make_move(chosen_move) {
            println!("[Error]: {error}");
            continue;
        }

        if let Some(result) = board.check_winner() {
            match result {
                TerminalStates::Winner(sym) => println!("{sym} has won!"),
                TerminalStates::Tie => println!("it is a tie"),
            }
            println!("{board}");
            break;
        }
    }
}

#[derive(Clone)]
struct Board {
    grid: [Option<Symbol>; 9],
    turn: Symbol,
    move_stack: Vec<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Symbol {
    X,
    O,
}

enum TerminalStates {
    Winner(Symbol),
    Tie,
}

fn minimax(board: &Board) -> usize {
    let mut board = board.clone();
    let mut best_score = -999;
    let mut best_move = 0;
    let turn = board.turn;

    for idx in 0..9 {
        let Ok(_) = board.make_move(idx) else {
            continue;
        };

        let score = get_best_score(&mut board, turn, 0);

        board.undo_move().unwrap();

        if score > best_score {
            best_score = score;
            best_move = idx;
        }
    }

    best_move
}

fn get_best_score(board: &mut Board, maximizing_sym: Symbol, depth: i32) -> i32 {
    if let Some(state) = board.check_winner() {
        return match state {
            TerminalStates::Winner(symbol) => {
                if symbol == maximizing_sym {
                    10 - depth
                } else {
                    -10 + depth
                }
            }
            TerminalStates::Tie => 0,
        };
    }

    if board.turn == maximizing_sym {
        let mut best_score = i32::MIN;

        for idx in 0..9 {
            let Ok(_) = board.make_move(idx) else {
                continue;
            };

            let score = get_best_score(board, maximizing_sym, depth + 1);

            board.undo_move().unwrap();

            best_score = best_score.max(score);
        }

        best_score
    } else {
        let mut worst_score = i32::MAX;

        for idx in 0..9 {
            let Ok(_) = board.make_move(idx) else {
                continue;
            };

            let score = get_best_score(board, maximizing_sym, depth + 1);

            board.undo_move().unwrap();

            worst_score = worst_score.min(score);
        }

        worst_score
    }
}

impl Board {
    fn new() -> Self {
        let random = UNIX_EPOCH.elapsed().unwrap_or_default().as_millis();

        Self {
            grid: [None; 9],
            turn: if random % 2 == 0 {
                Symbol::X
            } else {
                Symbol::O
            },
            move_stack: Vec::new(),
        }
    }

    fn swap_turn(&mut self) {
        self.turn = match self.turn {
            Symbol::X => Symbol::O,
            Symbol::O => Symbol::X,
        };
    }

    fn get_move(&self) -> usize {
        let mut inp_buf = String::new();
        loop {
            print!("[in]: ");
            stdout().flush().unwrap();

            inp_buf.clear();
            stdin().read_line(&mut inp_buf).unwrap();
            inp_buf = inp_buf.trim().to_owned();

            if inp_buf == "q" {
                println!("Exiting..");
                exit(0);
            }

            let Ok(mut num) = inp_buf.parse::<usize>() else {
                continue;
            };

            if !(1..=9).contains(&num) {
                continue;
            }

            num -= 1;

            return num;
        }
    }

    fn make_move(&mut self, idx: usize) -> Result<(), &'static str> {
        if !(0..9).contains(&idx) {
            return Err("This position is out of bounds");
        }

        if self.grid[idx].is_some() {
            return Err("This position is already taken");
        }

        self.grid[idx] = Some(self.turn);

        self.move_stack.push(idx);
        self.swap_turn();
        Ok(())
    }

    fn undo_move(&mut self) -> Result<(), &'static str> {
        let idx = self
            .move_stack
            .pop()
            .ok_or("Move stack is empty, there are no earlier moves")?;
        self.grid[idx].take();
        self.swap_turn();
        Ok(())
    }

    fn check_winner(&self) -> Option<TerminalStates> {
        const WIN_STATES: [[usize; 3]; 8] = [
            [0, 1, 2],
            [3, 4, 5],
            [6, 7, 8],
            [0, 3, 6],
            [1, 4, 7],
            [2, 5, 8],
            [0, 4, 8],
            [2, 4, 6],
        ];

        for state in WIN_STATES {
            let line = state.map(|i| self.grid[i]);

            for sym in [Symbol::X, Symbol::O] {
                if line.iter().all(|&i| i == Some(sym)) {
                    return Some(TerminalStates::Winner(sym));
                }
            }
        }

        if self.grid.iter().all(|i| i.is_some()) {
            return Some(TerminalStates::Tie);
        }

        None
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Symbol::X => write!(f, "\x1b[32;1mX\x1b[0m"),
            Symbol::O => write!(f, "\x1b[31;1mO\x1b[0m"),
        }
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut board = vec![];

        for (i, (cell, idx)) in self.grid.iter().zip('1'..='9').enumerate() {
            match cell {
                Some(symbol) => {
                    if let Some(last) = self.move_stack.last()
                        && i == *last
                    {
                        board.push(format!("\x1b[7m{symbol}\x1b[0m"));
                    } else {
                        board.push(symbol.to_string());
                    }
                }
                None => {
                    board.push(format!("\x1b[2m{idx}\x1b[0m"));
                }
            }
        }

        write!(
            f,
            "
           +---+---+---+
           | {} | {} | {} |
           +---+---+---+
           | {} | {} | {} |
           +---+---+---+
           | {} | {} | {} |
           +---+---+---+
            ",
            board[0],
            board[1],
            board[2],
            board[3],
            board[4],
            board[5],
            board[6],
            board[7],
            board[8],
        )
    }
}
