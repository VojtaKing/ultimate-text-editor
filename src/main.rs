use ncurses::*;
use std::env;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    initscr();
    keypad(stdscr(), true);
    noecho();
    let mut x: usize = 0;
    let mut y: usize = 0;
    let mut screen: Vec<Vec<char>> = vec![vec![' '; COLS() as usize]; LINES() as usize];

    if args.len() >= 2 {
        if let Ok(file) = File::open(&args[1]) {
            let reader = BufReader::new(file);
            for (row_idx, line) in reader.lines().enumerate() {
                if row_idx >= LINES() as usize {
                    break;
                }
                if let Ok(line) = line {
                    for (col_idx, ch) in line.chars().enumerate() {
                        if col_idx >= COLS() as usize {
                            break;
                        }
                        screen[row_idx][col_idx] = ch;
                        mv(row_idx as i32, col_idx as i32);
                        addch(ch as u32);
                    }
                }
            }
            mv(0, 0);
            refresh();
        }
    }

    loop {
        let max_x = COLS;
        let max_y = LINES;
        if x > (max_x as usize) {
            y -= 1;
            x = 0;
        }
        let ch = getch();
        if ch == KEY_BACKSPACE {
            delch();
        } else if ch == KEY_RIGHT {
            x += 1
        } else if ch == KEY_LEFT {
            x -= 1
        } else if ch == KEY_UP {
            y -= 1
        } else if ch == KEY_DOWN {
            y += 1
        } else if ch == 19 {
            // Ctrl+S
            if args.len() < 2 {
                endwin();
                eprintln!("Usage: {} <filename>", args[0]);
                std::process::exit(1);
            }
            let mut file = File::create(&args[1]).unwrap_or_else(|e| {
                endwin();
                eprintln!("Error creating file '{}': {}", args[1], e);
                std::process::exit(1);
            });
            for row in &screen {
                if let Some(pos) = row.iter().rposition(|&c| c != ' ') {
                    let line: String = row[..=pos].iter().collect();
                    writeln!(file, "{}", line).unwrap();
                }
            }
        } else if ch == 3 {
            break;
        } else {
            let c = ch as u8 as char;
            addch(c as u32);
            screen[y][x] = c;
            x += 1;
            if x >= COLS() as usize {
                x = 0;
                y += 1;
                if y >= LINES() as usize {
                    y = 0;
                }
            }
        }
        mv(y as i32, x as i32);
        refresh();
    }
    endwin();
}
