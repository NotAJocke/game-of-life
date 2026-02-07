use std::{
    fmt::{self, Display},
    thread,
    time::Duration,
};

use minifb::{Key, Window, WindowOptions};

const NEIGHBORS: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

#[derive(Debug)]
struct Grid {
    width: usize,
    height: usize,
    data: Vec<u32>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: vec![0; width * height],
        }
    }

    pub fn new_random(width: usize, height: usize, density: f32) -> Self {
        let mut grid = Self::new(width, height);

        for i in 0..grid.data.len() {
            let rand = fastrand::f32();
            if rand < density {
                grid.data[i] = 1;
            }
        }

        grid
    }

    pub fn index(&self, x: usize, y: usize) -> u32 {
        self.data[y * self.width + x]
    }

    pub fn index_mut(&mut self, x: usize, y: usize) -> &mut u32 {
        &mut self.data[y * self.width + x]
    }

    pub fn is_inbounds(&self, x: isize, y: isize) -> bool {
        (0 <= x && x < self.width as isize) && (0 <= y && y < self.height as isize)
    }

    pub fn update(&self) -> Grid {
        let mut next = Grid::new(self.width, self.height);

        for y in 0..self.height {
            for x in 0..self.width {
                let is_alive = self.index(x, y) == 1;

                let mut alive_neighbors = 0;
                for neighbor in NEIGHBORS {
                    let (dx, dy) = (x as isize + neighbor.0, y as isize + neighbor.1);
                    if !self.is_inbounds(dx, dy) {
                        continue;
                    }

                    if self.index(dx as usize, dy as usize) == 1 {
                        alive_neighbors += 1;
                    }
                }

                // enough cells alive to keep it alive
                if is_alive && [2, 3].contains(&alive_neighbors) {
                    *next.index_mut(x, y) = 1;
                }
                // enough alive around to become alive
                else if !is_alive && alive_neighbors == 3 {
                    *next.index_mut(x, y) = 1;
                } else {
                    *next.index_mut(x, y) = 0;
                }
            }
        }

        next
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.data.chunks(self.width) {
            for &cell in row {
                let symbol = if cell == 1 { '█' } else { ' ' };
                write!(f, "{symbol}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn clear_console() {
    print!("\x1B[2J\x1B[H");
}

fn main() {
    #[allow(unused_mut)]
    let mut grid = Grid::new_random(300, 300, 0.4);

    // *grid.index_mut(0, 0) = true;
    // *grid.index_mut(1, 1) = true;
    // *grid.index_mut(2, 1) = true;
    // *grid.index_mut(1, 2) = true;
    // *grid.index_mut(0, 2) = true;

    // let count = 100000;
    // for i in 0..count {
    //     println!("{grid}");
    //     println!("{}/{count}", i + 1);
    //     thread::sleep(Duration::from_millis(1000 / 20));
    //     clear_console();
    //     grid = grid.update();
    // }

    let mut window = Window::new(
        "Test - ESC to exit",
        grid.width,
        grid.height,
        WindowOptions::default(),
    )
    .unwrap();

    window.set_target_fps(60);

    let mut buffer = vec![0u32; grid.width * grid.height];

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Convert grid cells to RGB pixels
        for i in 0..grid.data.len() {
            buffer[i] = if grid.data[i] == 1 {
                0xFFFFFF // alive = white
            } else {
                0x000000 // dead = black
            };
        }

        // Push to window
        window
            .update_with_buffer(&buffer, grid.width, grid.height)
            .unwrap();

        // Evolve simulation
        grid = grid.update();
    }
}
