
fn print_board(board: &[[u8; 3]; 3]) {
    for row in board {
        println!("{:?}", row);
    }
    println!();
}

fn is_valid(board: &[[u8; 3]; 3], row: usize, col: usize, num: u8) -> bool {
    // Проверяем строку
    for c in 0..3 {
        if board[row][c] == num {
            return false;
        }
    }
    // Проверяем колонку
    for r in 0..3 {
        if board[r][col] == num {
            return false;
        }
    }
    true
}

fn solve(board: &mut [[u8; 3]; 3]) -> bool {
    for row in 0..3 {
        for col in 0..3 {
            if board[row][col] == 0 {
                for num in 1..=3 {
                    if is_valid(board, row, col, num) {
                        board[row][col] = num;
                        if solve(board) {
                            return true;
                        }
                        board[row][col] = 0; // откат
                    }
                }
                return false; // нет подходящего числа
            }
        }
    }
    true // если дошли сюда → все клетки заполнены
}

// вызов
pub fn run_examples(){
    println!("📚 codewars 7 : уровень");
    let mut board: [[u8; 3]; 3] = [
        [1, 0, 0],
        [0, 2, 0],
        [0, 0, 3],
    ];

    println!("Начальное поле:");
    print_board(&board);

    if solve(&mut board) {
        println!("Решение:");
        print_board(&board);
    } else {
        println!("Нет решения.");
    }
    // is_valid проверяет, можно ли поставить число
    // solve ищет пустую клетку (0), пробует поставить 1..=3
    // Если число подходит → рекурсивно вызываем solve
    // Если дошли до тупика → откат (board[row][col] = 0)
    // Если все клетки заполнены → решение найдено 🎉
}