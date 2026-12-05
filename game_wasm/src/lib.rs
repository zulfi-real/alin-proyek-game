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

// Opsi 3 (Custom Map & Obstacle): arena lantai es dengan dua pilar dinding di dalamnya,
// sungai (Opsi 1) di sisi kanan, dan tiga Trainer dengan sudut pandang berbeda.
// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Sungai / Zona Angin
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 2, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 2, 2, 1, 2, 2, 2, 0, 1, 1, 3, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 2, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 1, 2, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 2, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 3, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

// Posisi awal pemain (tile (2, 7), rumput). Dipakai bila posisi tersimpan berada di dalam dinding.
const SPAWN_X: f32 = 32.0;
const SPAWN_Y: f32 = 112.0;

// Opsi 2 & 3: satu NPC Trainer. `patrol = Some((p1, p2))` membuatnya bolak-balik antara p1 dan p2,
// dengan `dir` selalu berupa vektor satuan arah geraknya: dir = (target - pos) / ||target - pos||.
#[derive(Clone, Copy)]
struct Trainer {
    pos: Vec2,
    dir: Vec2,
    range: f32,
    fov_degrees: f32,
    patrol: Option<(Vec2, Vec2)>,
    heading_to_p2: bool,
    speed: f32,
    color: [u8; 4],
    spotted: bool,
}

impl Trainer {
    fn stationary(pos: Vec2, dir: Vec2, range: f32, fov_degrees: f32, color: [u8; 4]) -> Self {
        Self {
            pos,
            dir: dir.normalize(),
            range,
            fov_degrees,
            patrol: None,
            heading_to_p2: true,
            speed: 0.0,
            color,
            spotted: false,
        }
    }

    fn patroller(
        p1: Vec2,
        p2: Vec2,
        speed: f32,
        range: f32,
        fov_degrees: f32,
        color: [u8; 4],
    ) -> Self {
        Self {
            pos: p1,
            dir: p2.sub(p1).normalize(),
            range,
            fov_degrees,
            patrol: Some((p1, p2)),
            heading_to_p2: true,
            speed,
            color,
            spotted: false,
        }
    }

    // Opsi 2 (Bab 3.1 & 3.2): vektor selisih + normalisasi menghasilkan arah gerak satuan.
    fn patrol_step(&mut self) {
        if let Some((p1, p2)) = self.patrol {
            let target = if self.heading_to_p2 { p2 } else { p1 };
            let to_target = target.sub(self.pos);
            if to_target.norm() <= self.speed {
                // Sampai di titik patroli: tempel ke titik, lalu balik menuju titik lainnya.
                self.pos = target;
                self.heading_to_p2 = !self.heading_to_p2;
                let next = if self.heading_to_p2 { p2 } else { p1 };
                let d = next.sub(self.pos);
                if d.norm() > 1e-6 {
                    self.dir = d.normalize();
                }
            } else {
                self.dir = to_target.normalize();
                self.pos = self.pos.add(self.dir.scale(self.speed));
            }
        }
    }
}

fn default_trainers() -> Vec<Trainer> {
    vec![
        // A: Trainer biru, diam menghadap kiri, FOV 60 derajat, jangkauan 72 px (aslinya).
        Trainer::stationary(
            Vec2::new(176.0, 96.0),
            Vec2::new(-1.0, 0.0),
            72.0,
            60.0,
            [40, 80, 220, 255],
        ),
        // B: Trainer oranye, patroli vertikal p1 -> p2 di sebelah kanan lantai es, FOV lebar 90 derajat.
        Trainer::patroller(
            Vec2::new(144.0, 32.0),
            Vec2::new(144.0, 112.0),
            0.6,
            56.0,
            90.0,
            [235, 140, 40, 255],
        ),
        // C: Trainer ungu di pojok kiri atas, menghadap diagonal ke lantai es,
        // FOV sempit 30 derajat tetapi jangkauan jauh 112 px.
        Trainer::stationary(
            Vec2::new(16.0, 16.0),
            Vec2::new(1.0, 1.0),
            112.0,
            30.0,
            [160, 80, 210, 255],
        ),
    ]
}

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
    trainers: Vec<Trainer>,
    spotted: bool,
    spotted_count: u32,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32, spotted_count: u32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainers: default_trainers(),
            spotted: false,
            spotted_count,
            input_mask: 0,
        };
        // Posisi tersimpan dari peta lama bisa jatuh di dalam dinding peta baru; kembalikan ke spawn.
        if engine.hits_wall(pos_x, pos_y) {
            engine.player_pos = Vec2::new(SPAWN_X, SPAWN_Y);
        }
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

    pub fn get_spotted_count(&self) -> u32 {
        self.spotted_count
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

        let was_spotted = self.spotted;
        let player = self.player_pos;
        for t in self.trainers.iter_mut() {
            t.patrol_step();
            t.spotted = trainer_can_see(t.pos, t.dir, player, t.range, t.fov_degrees);
        }
        self.spotted = self.trainers.iter().any(|t| t.spotted);
        // Hitung hanya saat transisi tidak terlihat -> terlihat (rising edge),
        // supaya tidak bertambah setiap frame selama pemain tetap terdeteksi.
        if self.spotted && !was_spotted {
            self.spotted_count += 1;
        }
        self.render();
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
        for i in 0..self.trainers.len() {
            let t = self.trainers[i];
            let (tx, ty) = (t.pos.x as i32, t.pos.y as i32);
            self.draw_rect(tx + 2, ty + 2, 12, 12, t.color);
            // Indikator arah hadap Trainer (dir sudah vektor satuan)
            let face_x = tx + 7 + (t.dir.x * 4.0) as i32;
            let face_y = ty + 7 + (t.dir.y * 4.0) as i32;
            self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

            if t.spotted {
                self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
                self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
            }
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
