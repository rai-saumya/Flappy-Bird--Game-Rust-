use macroquad::prelude::*;

const SCREEN_WIDTH: f32 = 400.0;
const SCREEN_HEIGHT: f32 = 600.0;

const BIRD_RADIUS: f32 = 14.0;
const GRAVITY: f32 = 900.0;
const FLAP_VELOCITY: f32 = -320.0;
const MAX_FALL_SPEED: f32 = 500.0;

const PIPE_WIDTH: f32 = 60.0;
const PIPE_GAP: f32 = 150.0;
const PIPE_SPEED: f32 = 150.0;
const PIPE_SPACING: f32 = 220.0;

const GROUND_HEIGHT: f32 = 40.0;

struct Bird {
    y: f32,
    velocity: f32,
}

impl Bird {
    fn new() -> Self {
        Bird {
            y: screen_height() / 2.0,
            velocity: 0.0,
        }
    }

    fn flap(&mut self) {
        self.velocity = FLAP_VELOCITY;
    }

    fn update(&mut self, dt: f32) {
        self.velocity += GRAVITY * dt;
        self.velocity = self.velocity.min(MAX_FALL_SPEED);
        self.y += self.velocity * dt;
    }

    fn x(&self) -> f32 {
        screen_width() * 0.3
    }
}

struct Pipe {
    x: f32,
    gap_y: f32,
    scored: bool,
}

impl Pipe {
    fn new(x: f32) -> Self {
        let gap_y = rand::gen_range(PIPE_GAP / 2.0 + 40.0, screen_height() - GROUND_HEIGHT - PIPE_GAP / 2.0 - 40.0);
        Pipe {
            x,
            gap_y,
            scored: false,
        }
    }

    fn top_rect(&self) -> Rect {
        Rect::new(self.x, 0.0, PIPE_WIDTH, self.gap_y - PIPE_GAP / 2.0)
    }

    fn bottom_rect(&self) -> Rect {
        let top = self.gap_y + PIPE_GAP / 2.0;
        Rect::new(self.x, top, PIPE_WIDTH, screen_height() - GROUND_HEIGHT - top)
    }
}

enum GameState {
    Playing,
    GameOver,
}

struct Game {
    bird: Bird,
    pipes: Vec<Pipe>,
    state: GameState,
    score: i32,
    best_score: i32,
}

impl Game {
    fn new() -> Self {
        let mut pipes = Vec::new();
        let mut x = screen_width() + 100.0;
        for _ in 0..4 {
            pipes.push(Pipe::new(x));
            x += PIPE_SPACING;
        }
        Game {
            bird: Bird::new(),
            pipes,
            state: GameState::Playing,
            score: 0,
            best_score: 0,
        }
    }

    fn reset(&mut self) {
        let best = self.best_score.max(self.score);
        *self = Game::new();
        self.best_score = best;
    }

    fn update(&mut self, dt: f32) {
        match self.state {
            GameState::Playing => {
                if is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left) {
                    self.bird.flap();
                }

                self.bird.update(dt);

                for pipe in self.pipes.iter_mut() {
                    pipe.x -= PIPE_SPEED * dt;
                }

                if let Some(first) = self.pipes.first() {
                    if first.x + PIPE_WIDTH < 0.0 {
                        self.pipes.remove(0);
                        let last_x = self.pipes.last().map(|p| p.x).unwrap_or(screen_width());
                        self.pipes.push(Pipe::new(last_x + PIPE_SPACING));
                    }
                }

                let bird_x = self.bird.x();
                for pipe in self.pipes.iter_mut() {
                    if !pipe.scored && pipe.x + PIPE_WIDTH < bird_x {
                        pipe.scored = true;
                        self.score += 1;
                    }
                }

                let bird_rect = Rect::new(
                    bird_x - BIRD_RADIUS,
                    self.bird.y - BIRD_RADIUS,
                    BIRD_RADIUS * 2.0,
                    BIRD_RADIUS * 2.0,
                );

                let hit_ground_or_ceiling = self.bird.y - BIRD_RADIUS <= 0.0
                    || self.bird.y + BIRD_RADIUS >= screen_height() - GROUND_HEIGHT;

                let hit_pipe = self.pipes.iter().any(|pipe| {
                    bird_rect.overlaps(&pipe.top_rect()) || bird_rect.overlaps(&pipe.bottom_rect())
                });

                if hit_ground_or_ceiling || hit_pipe {
                    self.best_score = self.best_score.max(self.score);
                    self.state = GameState::GameOver;
                }
            }
            GameState::GameOver => {
                if is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left) {
                    self.reset();
                }
            }
        }
    }

    fn draw(&self) {
        clear_background(SKYBLUE);

        for pipe in &self.pipes {
            let top = pipe.top_rect();
            let bottom = pipe.bottom_rect();
            draw_rectangle(top.x, top.y, top.w, top.h, GREEN);
            draw_rectangle(bottom.x, bottom.y, bottom.w, bottom.h, GREEN);
        }

        draw_rectangle(
            0.0,
            screen_height() - GROUND_HEIGHT,
            screen_width(),
            GROUND_HEIGHT,
            DARKBROWN,
        );

        draw_circle(self.bird.x(), self.bird.y, BIRD_RADIUS, YELLOW);

        draw_text(
            &format!("Score: {}", self.score),
            10.0,
            30.0,
            32.0,
            WHITE,
        );

        if let GameState::GameOver = self.state {
            let msg = "Game Over";
            let dims = measure_text(msg, None, 48, 1.0);
            draw_text(
                msg,
                screen_width() / 2.0 - dims.width / 2.0,
                screen_height() / 2.0 - 40.0,
                48.0,
                RED,
            );

            let sub = format!("Score: {}  Best: {}", self.score, self.best_score);
            let sub_dims = measure_text(&sub, None, 24, 1.0);
            draw_text(
                &sub,
                screen_width() / 2.0 - sub_dims.width / 2.0,
                screen_height() / 2.0,
                24.0,
                WHITE,
            );

            let hint = "Press SPACE or click to restart";
            let hint_dims = measure_text(hint, None, 20, 1.0);
            draw_text(
                hint,
                screen_width() / 2.0 - hint_dims.width / 2.0,
                screen_height() / 2.0 + 40.0,
                20.0,
                WHITE,
            );
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Flappy Rust".to_owned(),
        window_width: SCREEN_WIDTH as i32,
        window_height: SCREEN_HEIGHT as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();

    loop {
        let dt = get_frame_time();
        game.update(dt);
        game.draw();
        next_frame().await;
    }
}
