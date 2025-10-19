use rand::seq::SliceRandom;
use rand::{rng, Rng};
// src/lib.rs или src/main.rs
// ==========================
// Полноценный модуль решения и генерации судоку 9×9.
//
// Ключевые идеи:
// - Представляем поле как [[u8; 9]; 9], где 0 — пустая клетка.
// - Валидация числа: проверяем строку, колонку и 3×3 подсетку.
// - Решатель: классический backtracking (поиск пустой, перебор 1..=9).
// - Генерация: сначала строим полное корректное решение случайным образом,
//   затем "обнуляем" клетки по одной (симметрично), сохраняя уникальность.
// - Сложность задаётся количеством подсказок (clues): чем их меньше,
//   тем сложнее головоломка. Мы используем безопасные ориентиры по диапазонам.
//
// Подсказка по производительности: уникальность проверяем через "solve_count"
// (считаем решения до 2). Это позволяет вовремя остановиться, если решений больше одного.



pub type Board = [[u8; 9]; 9];

/// Уровни сложности: управляют целевым числом подсказок (заполненных клеток)
#[derive(Clone, Copy, Debug)]
pub enum Difficulty {
    Easy,    // ~36–40 подсказок
    Medium,  // ~32–35
    Hard,    // ~28–31
    Insane,  // ~24–27 (может генериться дольше)
}

/// Режим работы API
#[derive(Clone, Copy, Debug)]
pub enum Action {
    /// Решить переданный пазл (ожидайте Some(board) в `puzzle`)
    Solve,
    /// Сгенерировать новый пазл указанной сложности (игнорирует `puzzle`)
    Generate(Difficulty),
}

/// Красивый вывод доски в консоль.
pub fn print_board(board: &Board) {
    println!("┌─────────┬─────────┬─────────┐");
    for r in 0..9 {
        print!("│");
        for c in 0..9 {
            let ch = if board[r][c] == 0 { '.' } else { (b'0' + board[r][c]) as char };
            print!(" {} ", ch);
            if (c + 1) % 3 == 0 {
                print!("│");
            }
        }
        println!();
        if (r + 1) % 3 == 0 && r != 8 {
            println!("├─────────┼─────────┼─────────┤");
        }
    }
    println!("└─────────┴─────────┴─────────┘");
}

/// Проверка, можно ли поставить `num` в клетку (row, col)
/// — соблюдая правила судоку по строке, колонке и 3×3 квадрату.
fn is_valid(board: &Board, row: usize, col: usize, num: u8) -> bool {
    // Строка
    for c in 0..9 {
        if board[row][c] == num {
            return false;
        }
    }
    // Колонка
    for r in 0..9 {
        if board[r][col] == num {
            return false;
        }
    }
    // 3×3 блок
    let br = (row / 3) * 3;
    let bc = (col / 3) * 3;
    for r in br..br + 3 {
        for c in bc..bc + 3 {
            if board[r][c] == num {
                return false;
            }
        }
    }
    true
}

/// Находит следующую пустую клетку (0). Возвращает Some((r, c)) или None, если пустых нет.
fn find_empty(board: &Board) -> Option<(usize, usize)> {
    for r in 0..9 {
        for c in 0..9 {
            if board[r][c] == 0 {
                return Some((r, c));
            }
        }
    }
    None
}

/// Классический бэктрекинг-решатель.
/// Возвращает true, если решение найдено (board становится решением).
pub fn solve(board: &mut Board) -> bool {
    if let Some((r, c)) = find_empty(board) {
        // Для рандомизации решения (полезно при генерации) — перетасуем кандидаты:
        let mut digits: [u8; 9] = [1,2,3,4,5,6,7,8,9];
        digits.shuffle(&mut rng());

        for &num in digits.iter() {
            if is_valid(board, r, c, num) {
                board[r][c] = num;
                if solve(board) {
                    return true;
                }
                board[r][c] = 0; // откат
            }
        }
        false // ни один кандидат не подошёл
    } else {
        true // пустых нет → решено
    }
}

/// Подсчёт числа решений (останавливается на 2).
/// Нужен для проверки уникальности при генерации.
fn solve_count(board: &mut Board, limit: usize) -> usize {
    // Если limit == 1: проверяет, есть ли хотя бы одно решение.
    // Если limit == 2: проверяет уникальность (0, 1 или ≥2 решений).
    fn helper(b: &mut Board, remaining: &mut usize, count: &mut usize) {
        if *remaining == 0 || *count >= *remaining {
            return;
        }
        if let Some((r, c)) = find_empty(b) {
            // Перебираем в естественном порядке — здесь порядок не важен:
            for num in 1..=9 {
                if is_valid(b, r, c, num) {
                    b[r][c] = num;
                    helper(b, remaining, count);
                    if *count >= *remaining {
                        b[r][c] = 0;
                        return;
                    }
                    b[r][c] = 0;
                }
            }
        } else {
            *count += 1; // нашли решение
        }
    }

    let mut tmp = *board;
    let mut remaining = limit;
    let mut count = 0usize;
    helper(&mut tmp, &mut remaining, &mut count);
    count
}

/// Случайно и корректно заполняет всю доску (полное решение).
fn random_full_solution() -> Board {
    let mut board: Board = [[0; 9]; 9];
    solve(&mut board); // благодаря случайному порядку цифр получаем «разные» решения
    board
}

/// Целевое количество подсказок для сложности.
/// (Чем меньше подсказек, тем сложнее. Реальный разброс — ориентир.)
fn target_clues(diff: Difficulty) -> std::ops::RangeInclusive<usize> {
    match diff {
        Difficulty::Easy   => 36..=40,
        Difficulty::Medium => 32..=35,
        Difficulty::Hard   => 28..=31,
        Difficulty::Insane => 24..=27,
    }
}

/// Пробуем удалять пары клеток симметрично, сохраняя уникальность.
/// Возвращаем итоговую головоломку (0 — пусто).
fn carve_holes_with_uniqueness(solved: Board, diff: Difficulty) -> Board {
    // Индексы всех клеток:
    let mut cells: Vec<(usize, usize)> = (0..9)
        .flat_map(|r| (0..9).map(move |c| (r, c)))
        .collect();

    // Перемешаем порядок удаления, чтобы картинка менялась между пусками.
    cells.shuffle(&mut rng());

    // Помним, что мы удаляем в парах симметрии (по центру) — это «приятнее» на вид.
    // Для нечётного размера (9) центральная клетка (4,4) — особая: удаляется одна, без пары.
    let target = target_clues(diff);
    let mut rng = rng();

    // Начинаем с полного решения — все 81 подсказка.
    let mut puzzle = solved;

    // Сколько подсказок сейчас (не-нули)
    let mut clues = 81usize;

    // Максимум попыток — чтобы не зациклиться (особенно на Insane)
    let max_attempts = 5000usize;
    let mut attempts = 0usize;

    'outer: for &(r, c) in &cells {
        if attempts >= max_attempts {
            break;
        }

        // Координаты «зеркала» клетки относительно центра:
        let sr = 8 - r;
        let sc = 8 - c;

        // Пропустим, если уже обнуляли
        if puzzle[r][c] == 0 {
            continue;
        }

        // Сохраним, что стояло
        let a = puzzle[r][c];
        let mut removed = vec![(r, c, a)];
        puzzle[r][c] = 0;
        let mut delta = 1usize;

        // Если зеркальная другая клетка и не та же самая — тоже уберём
        if (sr, sc) != (r, c) && puzzle[sr][sc] != 0 {
            let b = puzzle[sr][sc];
            removed.push((sr, sc, b));
            puzzle[sr][sc] = 0;
            delta += 1;
        }

        // Быстрая нижняя граница: не уходить ниже минимума диапазона слишком резко,
        // чтобы не тратить время на обратные откаты слишком часто.
        if clues.saturating_sub(delta) < *target.start() {
            // Вернём обратно — рано
            for (rr, cc, val) in removed {
                puzzle[rr][cc] = val;
            }
            attempts += 1;
            continue;
        }

        // Проверим уникальность: должно быть ровно 1 решение
        let mut copy = puzzle;
        let n = solve_count(&mut copy, 2);

        if n == 1 {
            // Хорошо, оставляем нули
            clues -= delta;

            // Иногда («разбавить» структуру) позволим случайно пропустить симметрию
            // и удалить одну случайную одиночную клетку:
            if rng.random_bool(0.05) && clues > *target.end() {
                // найдём любую непустую клетку и обнулим, если не ломает уникальность
                let mut singles: Vec<(usize, usize)> = (0..9)
                    .flat_map(|rr| (0..9).map(move |cc| (rr, cc)))
                    .filter(|&(rr, cc)| puzzle[rr][cc] != 0)
                    .collect();
                singles.shuffle(&mut rng);
                if let Some((rr, cc)) = singles.into_iter().next() {
                    let val = puzzle[rr][cc];
                    puzzle[rr][cc] = 0;
                    let mut copy2 = puzzle;
                    if solve_count(&mut copy2, 2) == 1 {
                        clues -= 1;
                    } else {
                        puzzle[rr][cc] = val; // откат
                    }
                }
            }

            // Если попали в целевой коридор — можно остановиться.
            if target.contains(&clues) {
                break 'outer;
            }
        } else {
            // Плохая идея: решений 0 (сломали) или ≥2 (неуникально) — откат
            for (rr, cc, val) in removed {
                puzzle[rr][cc] = val;
            }
        }

        attempts += 1;
    }

    puzzle
}

/// Сгенерировать новую головоломку указанной сложности + вернуть её решение.
pub fn generate_puzzle(diff: Difficulty) -> (Board, Board) {
    // 1) строим случайное полное решение
    let solved = random_full_solution();
    // 2) «выкапываем» клетки сохраняя уникальность ответа
    let puzzle = carve_holes_with_uniqueness(solved, diff);
    (puzzle, solved)
}

/// Универсальная точка входа:
/// - если `puzzle` = Some(board) и `action` = Solve → решаем board;
/// - если `puzzle` = None и `action` = Generate(diff) → генерим новый пазл.
/// Возвращаем кортеж (puzzle, solved, ok):
/// - puzzle: исходная головоломка (или сгенерённая),
/// - solved: найденное решение (или полное решение для сгенерённой),
/// - ok: удалось ли решить (true/false).
pub fn sudoku_entry(puzzle: Option<Board>, action: Action) -> (Board, Board, bool) {
    match action {
        Action::Solve => {
            let p = puzzle.expect("Action::Solve ожидает Some(board)");
            let mut s = p;
            let ok = solve(&mut s);
            (p, s, ok)
        }
        Action::Generate(diff) => {
            let (p, s) = generate_puzzle(diff);
            // проверим на всякий случай, что решаемость ок:
            let mut check = p;
            let ok = solve(&mut check);
            (p, s, ok)
        }
    }
}

/// Ваш «внешний» вызов — сюда вы хотели встроить функционал.
/// Внутри покажу примеры:
/// 1) решение готового пазла;
/// 2) генерация для разных сложностей.
pub fn run_examples() {
    println!("📚 codewars 0 : уровень задач");

    // -------------------------------
    // Пример 1: Решить заданную судоку
    // 0 — пустая клетка.
    let given: Board = [
        [5,3,0, 0,7,0, 0,0,0],
        [6,0,0, 1,9,5, 0,0,0],
        [0,9,8, 0,0,0, 0,6,0],

        [8,0,0, 0,6,0, 0,0,3],
        [4,0,0, 8,0,3, 0,0,1],
        [7,0,0, 0,2,0, 0,0,6],

        [0,6,0, 0,0,0, 2,8,0],
        [0,0,0, 4,1,9, 0,0,5],
        [0,0,0, 0,8,0, 0,7,9],
    ];

    println!("\n— Решаем переданную судоку —");
    let (p1, s1, ok1) = sudoku_entry(Some(given), Action::Solve);
    println!("Исходное поле:");
    print_board(&p1);
    if ok1 {
        println!("Решение найдено:");
        print_board(&s1);
    } else {
        println!("Нет решения (некорректная головоломка).");
    }

    // -------------------------------
    // Пример 2: Генерация и решение для разных сложностей
    let diffs = [
        Difficulty::Easy,
        Difficulty::Medium,
        Difficulty::Hard,
        Difficulty::Insane,
    ];

    for d in diffs {
        println!("\n— Генерация: {:?} —", d);
        let (p, s, ok) = sudoku_entry(None, Action::Generate(d));
        println!("Головоломка:");
        print_board(&p);
        if ok {
            println!("Её решение:");
            print_board(&s);
        } else {
            println!("Что-то пошло не так (неразрешимая генерация — крайне маловероятно).");
        }
    }
}
