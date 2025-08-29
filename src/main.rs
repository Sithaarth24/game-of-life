use rand::{Rng, thread_rng};
use std::{
    io::{self, Read, Write, stdout},
    thread::sleep,
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    Alive,
    Dead,
}

#[derive(Clone, Debug)]
struct Pixel {
    state: State,
    tmp_state: State,
    tmp_alive_neighbours: i8,
    alive_neighbours: i8,
}

struct Space {
    size: usize,
    grid: Vec<Vec<Pixel>>,
    iter_count: u128,
}

fn clear_screen() {
    // ANSI escape code: clear screen + move cursor to top-left
    print!("\x1B[2J\x1B[1;1H");
    stdout().flush().unwrap(); // make sure it actually prints
}

impl Pixel {
    pub fn new() -> Self {
        Pixel {
            state: State::Dead,
            tmp_state: State::Dead,
            tmp_alive_neighbours: 0,
            alive_neighbours: 0,
        }
    }
}

impl Space {
    pub fn new(s: usize) -> Self {
        Space {
            size: s,
            grid: vec![vec![Pixel::new(); s]; s],
            iter_count: 0,
        }
    }

    pub fn init(&mut self) {
        let mut rng = thread_rng();
        for i in 1..self.size - 1 {
            for j in 1..self.size - 1 {
                if rng.gen_bool(0.3) {
                    self.grid[i][j].state = State::Alive;
                    self.grid[i][j].tmp_state = State::Alive;
                }
            }
        }
        for i in 1..self.size - 1 {
            for j in 1..self.size - 1 {
                let mut c = 0;
                c += usize::from(self.grid[i - 1][j - 1].state == State::Alive);
                c += usize::from(self.grid[i - 1][j].state == State::Alive);
                c += usize::from(self.grid[i - 1][j + 1].state == State::Alive);
                c += usize::from(self.grid[i][j - 1].state == State::Alive);
                c += usize::from(self.grid[i][j + 1].state == State::Alive);
                c += usize::from(self.grid[i + 1][j - 1].state == State::Alive);
                c += usize::from(self.grid[i + 1][j].state == State::Alive);
                c += usize::from(self.grid[i + 1][j + 1].state == State::Alive);
                self.grid[i][j].alive_neighbours += c as i8;
                self.grid[i][j].tmp_alive_neighbours += c as i8;
            }
        }
    }

    pub fn update_space(&mut self) {
        let g = &mut self.grid;
        for i in 1..self.size - 1 {
            for j in 1..self.size - 1 {
                let p = &mut g[i][j];
                let n = &mut p.alive_neighbours;
                match &p.state {
                    State::Alive => {
                        if *n < 2 || *n > 3 {
                            p.tmp_state = State::Dead;
                            g[i - 1][j].tmp_alive_neighbours -= 1;
                            g[i + 1][j].tmp_alive_neighbours -= 1;
                            g[i][j - 1].tmp_alive_neighbours -= 1;
                            g[i][j + 1].tmp_alive_neighbours -= 1;
                            g[i + 1][j + 1].tmp_alive_neighbours -= 1;
                            g[i + 1][j - 1].tmp_alive_neighbours -= 1;
                            g[i - 1][j + 1].tmp_alive_neighbours -= 1;
                            g[i - 1][j - 1].tmp_alive_neighbours -= 1;
                        }
                    }
                    State::Dead => {
                        if *n == 3 {
                            p.tmp_state = State::Alive;
                            g[i - 1][j].tmp_alive_neighbours += 1;
                            g[i + 1][j].tmp_alive_neighbours += 1;
                            g[i][j - 1].tmp_alive_neighbours += 1;
                            g[i][j + 1].tmp_alive_neighbours += 1;
                            g[i + 1][j + 1].tmp_alive_neighbours += 1;
                            g[i + 1][j - 1].tmp_alive_neighbours += 1;
                            g[i - 1][j + 1].tmp_alive_neighbours += 1;
                            g[i - 1][j - 1].tmp_alive_neighbours += 1;
                        }
                    }
                }
            }
        }

        for i in 0..self.size {
            for j in 0..self.size {
                g[i][j].state = g[i][j].tmp_state.clone();
                g[i][j].alive_neighbours = g[i][j].tmp_alive_neighbours.clone();
            }
        }

        self.print_grid();
    }

    pub fn print_grid(&self) {
        for row in &self.grid {
            for p in row {
                match p.state {
                    State::Alive => print!("██"),
                    State::Dead => print!("  "),
                }
            }
            println!();
        }
        sleep(Duration::from_millis(50));
        clear_screen()
    }
}

fn main() {
    let mut size = String::new();
    println!("Enter the size of grid:");
    io::stdin().read_line(&mut size).unwrap();
    clear_screen();
    let size: usize = size.trim().parse().unwrap();

    let mut space = Space::new(size);

    // space.grid[10][8].state = State::Alive;
    // space.grid[10][8].tmp_state = State::Alive;
    // space.grid[10][9].state = State::Alive;
    // space.grid[10][9].tmp_state = State::Alive;
    // space.grid[10][10].state = State::Alive;
    // space.grid[10][10].tmp_state = State::Alive;
    space.init();

    loop {
        space.update_space();
    }
}
