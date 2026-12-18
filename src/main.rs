use macroquad::prelude::*;

const BIRD_X: f32 = 120.0;
const BIRD_RADIUS: f32 = 16.0;
const PIPE_WIDTH: f32 = 72.0;
const PIPE_GAP: f32 = 176.0;
const GROUND_HEIGHT: f32 = 36.0;
const GRAVITY: f32 = 900.0;
const FLAP_VELOCITY: f32 = -330.0;

struct Pipe {
    x: f32,
    gap_y: f32,
    scored: bool,
}

#[macroquad::main("Flappy Bird")]
async fn main() {
    let mut bird_y = screen_height() * 0.45;
    let mut bird_velocity = 0.0;
    let mut pipes = Vec::new();
    let mut score = 0;
    let mut started = false;
    let mut game_over = false;
    pipes.push(new_pipe(screen_width() + 80.0));

    loop {
        let screen_w = screen_width();
        let screen_h = screen_height();
        let ground_y = screen_h - GROUND_HEIGHT;
        let dt = get_frame_time().min(0.05);
        let flap_pressed =
            is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left);

        if game_over && flap_pressed {
            bird_y = screen_h * 0.45;
            bird_velocity = 0.0;
            pipes.clear();
            pipes.push(new_pipe(screen_w + 80.0));
            score = 0;
            started = true;
            game_over = false;
        } else if !started && flap_pressed {
            started = true;
            bird_velocity = FLAP_VELOCITY;
        } else if started && !game_over && flap_pressed {
            bird_velocity = FLAP_VELOCITY;
        }

        if started && !game_over {
            bird_velocity += GRAVITY * dt;
            bird_y += bird_velocity * dt;

            for pipe in &mut pipes {
                pipe.x -= 190.0 * dt;
                if !pipe.scored && pipe.x + PIPE_WIDTH < BIRD_X {
                    pipe.scored = true;
                    score += 1;
                }
            }
            pipes.retain(|pipe| pipe.x + PIPE_WIDTH > 0.0);

            if pipes.last().is_none_or(|pipe| pipe.x < screen_w - 230.0) {
                pipes.push(new_pipe(screen_w + 20.0));
            }

            let hit_ground_or_ceiling =
                bird_y - BIRD_RADIUS < 0.0 || bird_y + BIRD_RADIUS > ground_y;
            let hit_pipe = pipes.iter().any(|pipe| {
                let overlaps_pipe =
                    BIRD_X + BIRD_RADIUS > pipe.x && BIRD_X - BIRD_RADIUS < pipe.x + PIPE_WIDTH;
                let gap_top = pipe.gap_y - PIPE_GAP * 0.5;
                let gap_bottom = pipe.gap_y + PIPE_GAP * 0.5;
                overlaps_pipe
                    && (bird_y - BIRD_RADIUS < gap_top || bird_y + BIRD_RADIUS > gap_bottom)
            });
            if hit_ground_or_ceiling || hit_pipe {
                game_over = true;
            }
        }

        clear_background(Color::from_rgba(112, 195, 245, 255));

        for pipe in &pipes {
            let gap_top = pipe.gap_y - PIPE_GAP * 0.5;
            let gap_bottom = pipe.gap_y + PIPE_GAP * 0.5;
            draw_rectangle(pipe.x, 0.0, PIPE_WIDTH, gap_top, GREEN);
            draw_rectangle(pipe.x, gap_bottom, PIPE_WIDTH, ground_y - gap_bottom, GREEN);
            draw_rectangle(
                pipe.x - 5.0,
                gap_top - 18.0,
                PIPE_WIDTH + 10.0,
                18.0,
                DARKGREEN,
            );
            draw_rectangle(pipe.x - 5.0, gap_bottom, PIPE_WIDTH + 10.0, 18.0, DARKGREEN);
        }

        draw_rectangle(
            0.0,
            ground_y,
            screen_w,
            GROUND_HEIGHT,
            Color::from_rgba(222, 190, 112, 255),
        );
        draw_circle(BIRD_X, bird_y, BIRD_RADIUS, YELLOW);
        draw_circle(BIRD_X + 6.0, bird_y - 4.0, 3.0, WHITE);
        draw_circle(BIRD_X + 7.0, bird_y - 4.0, 1.5, BLACK);
        draw_text(&score.to_string(), screen_w * 0.5 - 10.0, 56.0, 42.0, WHITE);

        if !started {
            draw_centered_text("FLAPPY BIRD", screen_h * 0.38, 42.0, WHITE);
            draw_centered_text("Press SPACE or click to flap", screen_h * 0.48, 24.0, WHITE);
        } else if game_over {
            draw_centered_text("GAME OVER", screen_h * 0.42, 42.0, WHITE);
            draw_centered_text(
                "Press SPACE or click to restart",
                screen_h * 0.51,
                24.0,
                WHITE,
            );
        }

        next_frame().await;
    }
}

fn new_pipe(x: f32) -> Pipe {
    let lower = (PIPE_GAP * 0.5 + 32.0).max(130.0);
    let upper = (screen_height() - GROUND_HEIGHT - PIPE_GAP * 0.5 - 32.0).max(lower + 1.0);
    Pipe {
        x,
        gap_y: macroquad::rand::gen_range(lower, upper),
        scored: false,
    }
}

fn draw_centered_text(text: &str, y: f32, font_size: f32, color: Color) {
    let dimensions = measure_text(text, None, font_size as u16, 1.0);
    draw_text(
        text,
        (screen_width() - dimensions.width) * 0.5,
        y,
        font_size,
        color,
    );
}
