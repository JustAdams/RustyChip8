use chip8::Chip8;
use chip8::rom::ROM;
use macroquad::audio;
use macroquad::color::{BLACK, WHITE};
use macroquad::input::{KeyCode, is_key_down, is_key_pressed};
use macroquad::prelude::draw_text;
use macroquad::shapes::{draw_line, draw_rectangle};
use macroquad::time::get_frame_time;
use macroquad::window::{Conf, clear_background, next_frame};
use std::env;

const SCALE: f32 = 10.0;
const GAME_HEIGHT: f32 = chip8::HEIGHT as f32 * SCALE;
const GAME_WIDTH: f32 = chip8::WIDTH as f32 * SCALE;

const CYCLES_PER_FRAME: usize = 10; // running at 600 cycles per second

fn window_conf() -> Conf {
    Conf {
        window_title: "Chip8".to_owned(),
        window_height: GAME_HEIGHT as i32,
        window_width: GAME_WIDTH as i32 + 250,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let debug_mode: bool = true;
    let sound = audio::load_sound("resources/sound.wav").await.unwrap();
    let args: Vec<String> = env::args().collect();
    let mut rom_path = "outlaw.ch8";
    if args.len() > 1 {
        rom_path = &args[1];
    }

    let rom: ROM = ROM::new(format!("ROMs/{rom_path}").as_str());
    let mut chip8: Chip8 = Chip8::new();
    (&mut chip8).load_rom(rom);

    let mut is_running: bool = true;

    let mut curr_timer = 0.0;
    let timer_update = 60.0;

    while is_running {
        // input
        if is_key_pressed(KeyCode::Escape) {
            is_running = false;
        }

        get_user_input(&mut chip8);

        // update timers by 60Hz
        if curr_timer < timer_update {
            curr_timer += get_frame_time();
            chip8.decrement_timers(1);
        } else {
            curr_timer = 0.0;
        }
        if chip8.sound_timer > 0 {
            audio::play_sound_once(&sound);
            chip8.sound_timer = 1;
        }

        // execute
        for _ in 0..CYCLES_PER_FRAME {
            (&mut chip8).cycle();
        }

        // draw display to terminal
        clear_background(BLACK);
        for row in 0..chip8::HEIGHT {
            let y_coord = row as f32 * SCALE;
            for col in 0..chip8::WIDTH {
                let x_coord = col as f32 * SCALE;
                match chip8.display.get_pixel(row, col) {
                    true => draw_rectangle(x_coord, y_coord, SCALE, SCALE, WHITE),
                    false => {
                        // Not drawing a black square because the screen is set black each loop
                    }
                }
            }
        }

        // draw debug details
        draw_line(GAME_WIDTH, 0.0, GAME_WIDTH, GAME_HEIGHT, 2.0, WHITE);

        if debug_mode {
            let mut pressed_keys: Vec<u8> = vec![];
            for &(keycode, chip8_key) in &KEY_MAP {
                if chip8.keypad[chip8_key as usize] {
                    pressed_keys.push(chip8_key);
                }
            }

            let mut draw_y = 25.0;
            for key in pressed_keys {
                draw_text(
                    format!("Current Input: {:#02x}", key).as_str(),
                    GAME_WIDTH + 10.0,
                    draw_y,
                    25.0,
                    WHITE,
                );
                draw_y += 25.0;
            }
        }

        next_frame().await
    }
}

const KEY_MAP: [(KeyCode, u8); 16] = [
    (KeyCode::Key1, 0x1),
    (KeyCode::Key2, 0x2),
    (KeyCode::Key3, 0x3),
    (KeyCode::Key4, 0xC),
    (KeyCode::Q, 0x4),
    (KeyCode::W, 0x5),
    (KeyCode::E, 0x6),
    (KeyCode::R, 0xD),
    (KeyCode::A, 0x7),
    (KeyCode::S, 0x8),
    (KeyCode::D, 0x9),
    (KeyCode::F, 0xE),
    (KeyCode::Z, 0xA),
    (KeyCode::X, 0x0),
    (KeyCode::C, 0xB),
    (KeyCode::V, 0xF),
];

fn get_user_input(chip8: &mut Chip8) {
    // every pressed key in the keypad will be marked as true within the chip8 keypad
    for &(keycode, chip8_key) in &KEY_MAP {
        chip8.keypad[chip8_key as usize] = is_key_down(keycode);
    }
}
