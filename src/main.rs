use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct SudokuBoard {
    grid: [[u8; 9]; 9],
    candidates: [[[bool; 9]; 9]; 9],
}

impl SudokuBoard {
    pub fn new(initial: [[u8; 9]; 9]) -> Self {
        let mut board = SudokuBoard {
            grid: initial,
            candidates: [[[true; 9]; 9]; 9],
        };
        board.initialize_candidates();
        board
    }

    fn initialize_candidates(&mut self) {
        for i in 0..9 {
            for j in 0..9 {
                if self.grid[i][j] != 0 {
                    for k in 0..9 {
                        self.candidates[i][j][k] = false;
                    }
                    self.eliminate_from_peers(i, j, (self.grid[i][j] - 1) as usize);
                }
            }
        }
    }

    fn eliminate_from_peers(&mut self, row: usize, col: usize, value: usize) {
        for c in 0..9 {
            if c != col {
                self.candidates[row][c][value] = false;
            }
        }

        for r in 0..9 {
            if r != row {
                self.candidates[r][col][value] = false;
            }
        }

        let box_row = (row / 3) * 3;
        let box_col = (col / 3) * 3;
        for r in box_row..box_row + 3 {
            for c in box_col..box_col + 3 {
                if r != row || c != col {
                    self.candidates[r][c][value] = false;
                }
            }
        }
    }

    fn place_number(&mut self, row: usize, col: usize, value: u8) -> bool {
        if self.grid[row][col] != 0 || !self.candidates[row][col][value as usize - 1] {
            return false;
        }

        self.grid[row][col] = value;
        self.eliminate_from_peers(row, col, value as usize - 1);

        for k in 0..9 {
            self.candidates[row][col][k] = false;
        }

        true
    }

    fn is_complete(&self) -> bool {
        for i in 0..9 {
            for j in 0..9 {
                if self.grid[i][j] == 0 {
                    return false;
                }
            }
        }
        true
    }

    fn is_valid(&self) -> bool {
        for row in 0..9 {
            let mut seen = [false; 9];
            for col in 0..9 {
                if self.grid[row][col] != 0 {
                    let idx = (self.grid[row][col] - 1) as usize;
                    if seen[idx] {
                        return false;
                    }
                    seen[idx] = true;
                }
            }
        }

        for col in 0..9 {
            let mut seen = [false; 9];
            for row in 0..9 {
                if self.grid[row][col] != 0 {
                    let idx = (self.grid[row][col] - 1) as usize;
                    if seen[idx] {
                        return false;
                    }
                    seen[idx] = true;
                }
            }
        }

        for box_row in 0..3 {
            for box_col in 0..3 {
                let mut seen = [false; 9];
                for r in 0..3 {
                    for c in 0..3 {
                        let row = box_row * 3 + r;
                        let col = box_col * 3 + c;
                        if self.grid[row][col] != 0 {
                            let idx = (self.grid[row][col] - 1) as usize;
                            if seen[idx] {
                                return false;
                            }
                            seen[idx] = true;
                        }
                    }
                }
            }
        }

        true
    }

    fn get_candidates(&self, row: usize, col: usize) -> Vec<u8> {
        if self.grid[row][col] != 0 {
            return vec![];
        }

        (0..9)
            .filter(|&i| self.candidates[row][col][i])
            .map(|i| i as u8 + 1)
            .collect()
    }

    fn find_best_cell(&self) -> Option<(usize, usize, Vec<u8>)> {
        let mut best = None;
        let mut min_candidates = 10;

        for i in 0..9 {
            for j in 0..9 {
                if self.grid[i][j] == 0 {
                    let candidates = self.get_candidates(i, j);
                    if candidates.is_empty() {
                        return None;
                    }
                    if candidates.len() < min_candidates {
                        min_candidates = candidates.len();
                        best = Some((i, j, candidates));
                        if min_candidates == 1 {
                            break;
                        }
                    }
                }
            }
        }
        best
    }
}

impl SudokuBoard {
    fn elimination(&mut self) -> bool {
        let mut changed = false;

        for i in 0..9 {
            for j in 0..9 {
                if self.grid[i][j] == 0 {
                    let candidates = self.get_candidates(i, j);
                    if candidates.len() == 1 {
                        self.place_number(i, j, candidates[0]);
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    fn lone_ranger(&mut self) -> bool {
        let mut changed = false;

        for row in 0..9 {
            for value in 1..=9 {
                let mut positions = vec![];
                for col in 0..9 {
                    if self.grid[row][col] == 0 && self.candidates[row][col][value - 1] {
                        positions.push(col);
                    }
                }
                if positions.len() == 1 {
                    self.place_number(row, positions[0], value as u8);
                    changed = true;
                }
            }
        }

        for col in 0..9 {
            for value in 1..=9 {
                let mut positions = vec![];
                for row in 0..9 {
                    if self.grid[row][col] == 0 && self.candidates[row][col][value - 1] {
                        positions.push(row);
                    }
                }
                if positions.len() == 1 {
                    self.place_number(positions[0], col, value as u8);
                    changed = true;
                }
            }
        }

        for box_row in 0..3 {
            for box_col in 0..3 {
                for value in 1..=9 {
                    let mut positions = vec![];
                    for r in 0..3 {
                        for c in 0..3 {
                            let row = box_row * 3 + r;
                            let col = box_col * 3 + c;
                            if self.grid[row][col] == 0 && self.candidates[row][col][value - 1] {
                                positions.push((row, col));
                            }
                        }
                    }
                    if positions.len() == 1 {
                        let (row, col) = positions[0];
                        self.place_number(row, col, value as u8);
                        changed = true;
                    }
                }
            }
        }

        changed
    }

    fn twins(&mut self) -> bool {
        let mut changed = false;

        for row in 0..9 {
            for col1 in 0..8 {
                for col2 in col1+1..9 {
                    if self.grid[row][col1] == 0 && self.grid[row][col2] == 0 {
                        let candidates1 = self.get_candidates(row, col1);
                        let candidates2 = self.get_candidates(row, col2);

                        if candidates1.len() == 2 && candidates1 == candidates2 {
                            for col in 0..9 {
                                if col != col1 && col != col2 && self.grid[row][col] == 0 {
                                    for &value in &candidates1 {
                                        if self.candidates[row][col][value as usize - 1] {
                                            self.candidates[row][col][value as usize - 1] = false;
                                            changed = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        changed
    }

    fn apply_humanistic_strategies(&mut self) -> bool {
        let mut total_changed = false;

        loop {
            let mut round_changed = false;

            if self.elimination() {
                round_changed = true;
            }

            if self.lone_ranger() {
                round_changed = true;
            }

            if self.twins() {
                round_changed = true;
            }

            if !round_changed {
                break;
            }
            total_changed = true;
        }

        total_changed
    }
}

struct WorkItem {
    board: SudokuBoard,
    #[allow(dead_code)]
    depth: usize,
}

pub struct ParallelSudokuSolver {
    max_depth: usize,
    use_humanistic: bool,
    num_threads: usize,
}

impl ParallelSudokuSolver {
    pub fn new() -> Self {
        let num_threads = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .min(8);

        Self {
            max_depth: 6,
            use_humanistic: true,
            num_threads,
        }
    }

    pub fn with_threads(mut self, threads: usize) -> Self {
        self.num_threads = threads;
        self
    }

    pub fn solve(&self, board: SudokuBoard) -> Option<SudokuBoard> {
        let mut working_board = board.clone();

        if self.use_humanistic {
            working_board.apply_humanistic_strategies();

            if working_board.is_complete() {
                return Some(working_board);
            }
        }

        self.solve_parallel(working_board)
    }

    fn solve_parallel(&self, board: SudokuBoard) -> Option<SudokuBoard> {
        let work_queue = Arc::new(Mutex::new(VecDeque::new()));
        let solution_found = Arc::new(AtomicBool::new(false));
        let (solution_tx, solution_rx) = mpsc::channel();

        let initial_work = self.generate_initial_work(board);
        {
            let mut queue = work_queue.lock().unwrap();
            for item in initial_work {
                queue.push_back(item);
            }
        }

        let mut handles = vec![];
        for thread_id in 0..self.num_threads {
            let work_queue = Arc::clone(&work_queue);
            let solution_found = Arc::clone(&solution_found);
            let solution_tx = solution_tx.clone();
            let use_humanistic = self.use_humanistic;

            let handle = thread::spawn(move || {
                let mut local_work = VecDeque::new();

                while !solution_found.load(Ordering::Relaxed) {
                    let work_item = {
                        let mut queue = work_queue.lock().unwrap();
                        queue.pop_front()
                    };

                    let current_item = if let Some(item) = work_item {
                        item
                    } else if let Some(item) = local_work.pop_front() {
                        item
                    } else {
                        let stolen = {
                            let mut queue = work_queue.lock().unwrap();
                            queue.pop_back()
                        };
                        if let Some(item) = stolen {
                            item
                        } else {
                            break;
                        }
                    };

                    if let Some(solution) = Self::solve_work_item(current_item, use_humanistic, &mut local_work) {
                        if solution_found.compare_exchange(false, true, Ordering::SeqCst, Ordering::Relaxed).is_ok() {
                            let _ = solution_tx.send(solution);
                            break;
                        }
                    }
                }

                println!(" Thread {} terminado", thread_id);
            });

            handles.push(handle);
        }

        drop(solution_tx);

        let solution = solution_rx.recv().ok();

        solution_found.store(true, Ordering::Relaxed);

        for handle in handles {
            let _ = handle.join();
        }

        solution
    }

    fn generate_initial_work(&self, board: SudokuBoard) -> Vec<WorkItem> {
        let mut work_items = vec![];
        self.generate_work_recursive(board, 0, &mut work_items);

        work_items
    }

    fn generate_work_recursive(&self, board: SudokuBoard, depth: usize, work_items: &mut Vec<WorkItem>) {
        if depth >= self.max_depth || board.is_complete() {
            work_items.push(WorkItem { board, depth });
            return;
        }

        if let Some((row, col, candidates)) = board.find_best_cell() {
            for &candidate in &candidates {
                let mut new_board = board.clone();
                if new_board.place_number(row, col, candidate) {
                    if self.use_humanistic {
                        new_board.apply_humanistic_strategies();
                    }

                    if new_board.is_valid() {
                        self.generate_work_recursive(new_board, depth + 1, work_items);
                    }
                }
            }
        }
    }

    fn solve_work_item(item: WorkItem, use_humanistic: bool, _local_work: &mut VecDeque<WorkItem>) -> Option<SudokuBoard> {
        let mut board = item.board;

        if use_humanistic {
            board.apply_humanistic_strategies();
        }

        if board.is_complete() {
            return Some(board);
        }

        if !board.is_valid() {
            return None;
        }

        Self::solve_sequential_recursive(board)
    }

    fn solve_sequential_recursive(board: SudokuBoard) -> Option<SudokuBoard> {
        if board.is_complete() {
            return Some(board);
        }

        if let Some((row, col, candidates)) = board.find_best_cell() {
            for &candidate in &candidates {
                let mut new_board = board.clone();
                if new_board.place_number(row, col, candidate) && new_board.is_valid() {
                    if let Some(solution) = Self::solve_sequential_recursive(new_board) {
                        return Some(solution);
                    }
                }
            }
        }

        None
    }
}

impl SudokuBoard {
    pub fn count_empty_cells(&self) -> usize {
        self.grid.iter()
            .flat_map(|row| row.iter())
            .filter(|&&cell| cell == 0)
            .count()
    }
}

fn main() {
    let puzzle = [
        [0, 0, 0, 0, 0, 6, 0, 0, 0],
        [0, 5, 9, 0, 0, 0, 0, 0, 8],
        [2, 0, 0, 0, 0, 8, 0, 0, 0],
        [0, 4, 5, 0, 0, 0, 0, 0, 0],
        [0, 0, 3, 0, 0, 0, 0, 0, 0],
        [0, 0, 6, 0, 0, 3, 0, 5, 4],
        [0, 0, 0, 3, 2, 5, 0, 0, 6],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
    ];



    let cpus = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);


    let board = SudokuBoard::new(puzzle);
    println!("Puzzle inicial:");

    let solver = ParallelSudokuSolver::new();
    let start_time = Instant::now();

    match solver.solve(board.clone()) {
        Some(solution) => {
            let elapsed = start_time.elapsed();
            println!("\n ¡Solución encontrada en {:?}!", elapsed);

            let empty_cells = board.count_empty_cells();
            println!("\n Estadísticas:");
            println!("   • Celdas vacías: {}", empty_cells);
            println!("   • Tiempo de resolución: {:?}", elapsed);

            let cells_per_ms = if elapsed.as_millis() > 0 {
                empty_cells as f64 / elapsed.as_millis() as f64
            } else {
                empty_cells as f64 / 0.001 // Asumir al menos 1μs
            };
            println!("   • Velocidad: {:.2} celdas/ms", cells_per_ms);

            if solution.is_valid() && solution.is_complete() {
                println!("   •  Solución verificada como válida");
            } else {
                println!("   •  Error: Solución inválida");
            }
        }
        None => {
            println!("\n No se encontró solución para este puzzle.");
        }
    }

    println!("\n Ejecutando benchmark con puzzles múltiples...");
    benchmark_multiple_puzzles();
}

fn benchmark_multiple_puzzles() {
    let puzzles = vec![
        [
            [0, 0, 0, 0, 0, 0, 0, 1, 0],
            [4, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 6, 0, 2],
            [0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0, 0],
        ],
    ];

    let solver = ParallelSudokuSolver::new();
    let start_time = Instant::now();
    let mut solved_count = 0;
    let mut total_cells = 0;

    for (i, puzzle) in puzzles.iter().enumerate() {
        let board = SudokuBoard::new(*puzzle);
        let empty_cells = board.count_empty_cells();
        total_cells += empty_cells;

        let puzzle_start = Instant::now();
        match solver.solve(board) {
            Some(solution) => {
                let puzzle_time = puzzle_start.elapsed();
                solved_count += 1;
                println!("Puzzle {} resuelto ({} celdas vacías, {:?})",
                         i + 1, empty_cells, puzzle_time);

                if !solution.is_valid() || !solution.is_complete() {
                    println!("Advertencia: Solución inválida detectada");
                }
            }
            None => {
                let puzzle_time = puzzle_start.elapsed();
                println!("Puzzle {} no resuelto ({} celdas vacías, {:?})",
                         i + 1, empty_cells, puzzle_time);
            }
        }
    }

    let total_time = start_time.elapsed();
    println!("\n Resultados del benchmark:");
    println!("• Puzzles resueltos: {}/{}", solved_count, puzzles.len());
    println!("• Celdas totales procesadas: {}", total_cells);
    println!("• Tiempo total: {:?}", total_time);


}










