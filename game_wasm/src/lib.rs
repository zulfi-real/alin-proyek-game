mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// Opsi 1 (Wind Zone): vektor gaya arus sungai w = (WIND_X, WIND_Y) yang ditambahkan
// ke kecepatan pemain setiap frame saat berada di tile 3.
const WIND_X: f32 = 0.0;
const WIND_Y: f32 = 0.7;

// Opsi 2 (NPC Trainer Patroli): titik patroli P1 <-> P2 dan kecepatan gerak.
const PATROL_P1: Vec2 = Vec2 { x: 176.0, y: 64.0 };
const PATROL_P2: Vec2 = Vec2 { x: 176.0, y: 112.0 };
const TRAINER_SPEED: f32 = 0.6;

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Sungai / Zona Angin
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 3, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    trainer_target: Vec2,
    spotted: bool,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(176.0, 96.0),
            trainer_dir: Vec2::new(0.0, -1.0),
            trainer_target: PATROL_P1,
            spotted: false,
            input_mask: 0,
        };
        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self) {
        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }
        // Opsi 1 (Bab 3.1): penjumlahan vektor, kecepatan akhir v = u + w.
        if tile == 3 {
            self.player_vel = self.player_vel.add(Vec2::new(WIND_X, WIND_Y));
        }

        let mut next = self.player_pos.add(self.player_vel);
        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }
        self.player_pos = next;

        self.update_trainer_patrol();

        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );
        self.render();
    }

    fn update_trainer_patrol(&mut self) {
        let to_target = self.trainer_target.sub(self.trainer_pos);
        let dist = to_target.norm();
        if dist <= TRAINER_SPEED {
            if dist > 1e-6 {
                self.trainer_dir = to_target.normalize();
            }
            self.trainer_pos = self.trainer_target;
            self.trainer_target = if self.trainer_target == PATROL_P1 {
                PATROL_P2
            } else {
                PATROL_P1
            };
        } else {
            let dir = to_target.normalize();
            let step = TRAINER_SPEED.min(dist);
            self.trainer_pos = self.trainer_pos.add(dir.scale(step));
            self.trainer_dir = dir;
        }
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    3 => [50, 110, 190, 255],
                    _ => [130, 200, 100, 255],
                };
                self.draw_rect(tx as i32 * 16, ty as i32 * 16, 16, 16, c);
                if MAP[ty][tx] == 3 {
                    // Panah arus sungai (searah vektor w, yaitu ke bawah).
                    let (x, y) = (tx as i32 * 16, ty as i32 * 16);
                    let a = [190, 225, 255, 255];
                    self.draw_rect(x + 7, y + 3, 2, 7, a);
                    self.draw_rect(x + 5, y + 9, 6, 2, a);
                    self.draw_rect(x + 6, y + 11, 4, 2, a);
                    self.draw_rect(x + 7, y + 13, 2, 1, a);
                }
            }
        }
        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
        self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);
        // Indikator arah hadap Trainer
        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;
        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }
        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trainer_patrol_and_los_update() {
        let mut engine = GameEngine::new(176.0, 32.0);
        assert_eq!(engine.trainer_pos, Vec2::new(176.0, 96.0));
        assert_eq!(engine.trainer_dir, Vec2::new(0.0, -1.0));
        assert_eq!(engine.trainer_target, PATROL_P1);

        // Jarak awal ke P1 = 32.0 px -> butuh 54 update (53 * 0.6 = 31.8, sisa 0.2 <= 0.6).
        for _ in 0..53 {
            engine.update();
            assert_eq!(engine.trainer_target, PATROL_P1);
            assert!(engine.trainer_pos.y > PATROL_P1.y);
            assert!((engine.trainer_dir.x).abs() < 1e-6 && (engine.trainer_dir.y + 1.0).abs() < 1e-6);
        }

        // Update ke-54 harus berhenti tepat di P1 tanpa overshoot dan membalik target ke P2.
        engine.update();
        assert_eq!(engine.trainer_pos, PATROL_P1);
        assert_eq!(engine.trainer_target, PATROL_P2);
        // Pada posisi P1 (176, 64) menghadap ke atas (0, -1), pemain di (176, 32) berjarak 32 <= 72 terlihat.
        assert!(engine.is_spotted());

        // Update berikutnya bergerak menuju P2 dan trainer_dir berbalik ke bawah (0, 1).
        engine.update();
        assert!(engine.trainer_pos.y > PATROL_P1.y);
        assert!((engine.trainer_dir.x).abs() < 1e-6 && (engine.trainer_dir.y - 1.0).abs() < 1e-6);
        assert!(!engine.is_spotted());

        // Sisa 80 update (karena akumulasi pembulatan f32 dari 0.6 membuat jarak di update ke-80 tersisa ~0.00012)
        // sehingga tepat berhenti di P2 pada update ke-81 dari P1.
        for _ in 0..80 {
            engine.update();
        }
        assert_eq!(engine.trainer_pos, PATROL_P2);
        assert_eq!(engine.trainer_target, PATROL_P1);
    }
}