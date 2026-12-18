use macroquad::prelude::*;
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::path::PathBuf;

const COLS: i32 = 24;
const ROWS: i32 = 18;
const CELL: f32 = 28.0;
const HUD_H: f32 = 52.0;
const STEP_TIME: f64 = 0.12; // seconds per move: smaller = faster (constant all game)

#[derive(Clone, Copy, PartialEq, Eq)]
struct Pos {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Playing,
    Paused,
    GameOver,
    Won,
}

struct Game {
    snake: VecDeque<Pos>, // front = head
    dir: Dir,
    queued: VecDeque<Dir>, // small input buffer so quick turns aren't dropped
    food: Pos,
    score: u32,
    best: u32,
    state: State,
    timer: f64,
}

impl Game {
    fn new(best: u32) -> Self {
        let start = Pos { x: COLS / 2, y: ROWS / 2 };
        let snake: VecDeque<Pos> = (0..3).map(|i| Pos { x: start.x - i, y: start.y }).collect();
        let mut game = Game {
            snake,
            dir: Dir::Right,
            queued: VecDeque::new(),
            food: start,
            score: 0,
            best,
            state: State::Playing,
            timer: 0.0,
        };
        game.spawn_food();
        game
    }

    fn spawn_food(&mut self) {
        let free: Vec<Pos> = (0..ROWS)
            .flat_map(|y| (0..COLS).map(move |x| Pos { x, y }))
            .filter(|p| !self.snake.contains(p))
            .collect();

        if free.is_empty() {
            self.state = State::Won;
            return;
        }
        self.food = free[rand::gen_range(0, free.len())];
    }

    fn read_input(&mut self) {
        let bindings = [
            (KeyCode::Up, Dir::Up),
            (KeyCode::W, Dir::Up),
            (KeyCode::Down, Dir::Down),
            (KeyCode::S, Dir::Down),
            (KeyCode::Left, Dir::Left),
            (KeyCode::A, Dir::Left),
            (KeyCode::Right, Dir::Right),
            (KeyCode::D, Dir::Right),
        ];

        for (key, d) in bindings {
            if is_key_pressed(key) {
                let last = self.queued.back().copied().unwrap_or(self.dir);
                if d != last && d != last.opposite() && self.queued.len() < 2 {
                    self.queued.push_back(d);
                }
            }
        }
    }

    fn update(&mut self, dt: f64) {
        self.timer += dt;
        if self.timer >= STEP_TIME {
            self.timer -= STEP_TIME;
            self.step();
        }
    }

    fn step(&mut self) {
        if let Some(d) = self.queued.pop_front() {
            self.dir = d;
        }

        let head = *self.snake.front().unwrap();
        let (dx, dy) = self.dir.delta();
        let next = Pos { x: head.x + dx, y: head.y + dy };
        let will_grow = next == self.food;

        let hits_wall = next.x < 0 || next.x >= COLS || next.y < 0 || next.y >= ROWS;
        // The tail cell frees up this tick unless we're growing, so it's safe to enter.
        let len = self.snake.len();
        let hits_body = self
            .snake
            .iter()
            .enumerate()
            .any(|(i, p)| *p == next && (will_grow || i != len - 1));

        if hits_wall || hits_body {
            self.state = State::GameOver;
            return;
        }

        self.snake.push_front(next);
        if will_grow {
            self.score += 1;
            if self.score > self.best {
                self.best = self.score;
                save_best(self.best); // saved immediately, so closing the window can't lose it
            }
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }
    }

    fn draw(&self) {
        clear_background(Color::from_rgba(18, 20, 28, 255));

        // Checkerboard
        for y in 0..ROWS {
            for x in 0..COLS {
                let shade = if (x + y) % 2 == 0 {
                    Color::from_rgba(30, 34, 46, 255)
                } else {
                    Color::from_rgba(26, 29, 40, 255)
                };
                draw_rectangle(x as f32 * CELL, HUD_H + y as f32 * CELL, CELL, CELL, shade);
            }
        }

        // Food
        let (fx, fy) = cell_origin(self.food);
        draw_circle(fx + CELL / 2.0, fy + CELL / 2.0, CELL * 0.36, Color::from_rgba(240, 80, 90, 255));
        draw_circle(fx + CELL / 2.0 - 3.0, fy + CELL / 2.0 - 3.0, CELL * 0.08, Color::from_rgba(255, 190, 195, 255));

        // Snake body, fading from head to tail
        let n = self.snake.len().max(1) as f32;
        for (i, p) in self.snake.iter().enumerate() {
            let t = i as f32 / n;
            let color = Color::new(0.30 - 0.15 * t, 0.90 - 0.40 * t, 0.45 - 0.10 * t, 1.0);
            let (x, y) = cell_origin(*p);
            draw_rectangle(x + 1.5, y + 1.5, CELL - 3.0, CELL - 3.0, color);
        }

        // Eyes
        if let Some(head) = self.snake.front() {
            let (hx, hy) = cell_origin(*head);
            let (cx, cy) = (hx + CELL / 2.0, hy + CELL / 2.0);
            let (dx, dy) = self.dir.delta();
            let (fx, fy) = (dx as f32, dy as f32);
            let (px, py) = (-fy, fx); // perpendicular to facing direction
            for side in [-1.0f32, 1.0] {
                let ex = cx + fx * 5.0 + px * side * 6.0;
                let ey = cy + fy * 5.0 + py * side * 6.0;
                draw_circle(ex, ey, 3.4, WHITE);
                draw_circle(ex + fx, ey + fy, 1.7, BLACK);
            }
        }

        // HUD
        draw_rectangle(0.0, 0.0, screen_width(), HUD_H, Color::from_rgba(12, 14, 20, 255));
        draw_text(&format!("Score: {}", self.score), 16.0, 35.0, 32.0, WHITE);
        let best = format!("Best: {}", self.best);
        let dims = measure_text(&best, None, 32, 1.0);
        draw_text(&best, screen_width() - dims.width - 16.0, 35.0, 32.0, Color::from_rgba(255, 215, 100, 255));

        match self.state {
            State::Playing => {}
            State::Paused => overlay("PAUSED", "Press P or Space to resume"),
            State::GameOver => overlay("GAME OVER", "Press Enter or Space to play again"),
            State::Won => overlay("YOU WIN!", "Press Enter or Space to play again"),
        }
    }
}

/// The best score lives in a small file in your home folder: ~/.snake_best_score
fn best_score_path() -> PathBuf {
    let home = env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    home.unwrap_or_else(|| PathBuf::from(".")).join(".snake_best_score")
}

fn load_best() -> u32 {
    fs::read_to_string(best_score_path())
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

fn save_best(best: u32) {
    let _ = fs::write(best_score_path(), best.to_string());
}

fn cell_origin(p: Pos) -> (f32, f32) {
    (p.x as f32 * CELL, HUD_H + p.y as f32 * CELL)
}

fn draw_centered(text: &str, y: f32, size: u16, color: Color) {
    let dims = measure_text(text, None, size, 1.0);
    draw_text(text, (screen_width() - dims.width) / 2.0, y, size as f32, color);
}

fn overlay(title: &str, subtitle: &str) {
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.6));
    let mid = screen_height() / 2.0;
    draw_centered(title, mid - 10.0, 64, WHITE);
    draw_centered(subtitle, mid + 30.0, 26, LIGHTGRAY);
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_owned(),
        window_width: (COLS as f32 * CELL) as i32,
        window_height: (ROWS as f32 * CELL + HUD_H) as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);
    let mut game = Game::new(load_best());

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        let toggle_pause = is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Space);
        let restart = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space);

        match game.state {
            State::Playing => {
                if toggle_pause {
                    game.state = State::Paused;
                } else {
                    game.read_input();
                    game.update(get_frame_time() as f64);
                }
            }
            State::Paused => {
                if toggle_pause {
                    game.state = State::Playing;
                    game.timer = 0.0;
                }
            }
            State::GameOver | State::Won => {
                if restart {
                    game = Game::new(game.best);
                }
            }
        }

        game.draw();
        next_frame().await;
    }
}
