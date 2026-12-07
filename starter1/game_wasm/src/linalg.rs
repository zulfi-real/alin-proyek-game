use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }

    pub fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }

    pub fn scale(self, s: f32) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }

    /// TUGAS 1 (Bab 3.2): Hitung hasil kali titik `u . v`.
    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// TUGAS 2 (Bab 3.2): Hitung norma Euclidean (panjang vektor) `||v||`.
    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// TUGAS 3 (Bab 3.2): Normalisasi vektor (kembalikan `(0, 0)` jika normanya kurang dari `1e-6`).
    pub fn normalize(self) -> Vec2 {
        let len = self.norm();
        if len < 1e-6 {
            Vec2::new(0.0, 0.0)
        } else {
            self.scale(1.0 / len)
        }
    }

    /// TUGAS 4 (Bab 3.3): Proyeksikan vektor `u` (`self`) secara ortogonal pada vektor `a`.
    /// Rumus `proj_a(u) = ((u . a) / (a . a)) * a`
    /// Kembalikan `(0, 0)` jika `a . a` kurang dari `1e-12` untuk menghindari pembagian dengan nol.
    pub fn project_onto(self, a: Vec2) -> Vec2 {
        let denom = a.dot(a);
        if denom < 1e-12 {
            Vec2::new(0.0, 0.0)
        } else {
            a.scale(self.dot(a) / denom)
        }
    }

    /// TUGAS 5 (Bab 3.3): Hitung kecepatan luncur dengan mengurangi komponen yang sejajar dengan vektor normal dinding.
    /// Rumus `v_slide = v - proj_normal(v)`
    pub fn slide_along_wall(self, wall_normal: Vec2) -> Vec2 {
        self.sub(self.project_onto(wall_normal))
    }
}

/// TUGAS 6 (Bab 3.2): Deteksi pemain dalam jangkauan dan sudut pandang Trainer.
/// Kembalikan `true` jika jarak ke pemain tidak melebihi `range` dan sudut antara arah
/// hadap Trainer dan arah ke pemain tidak melebihi `fov_degrees / 2`.
pub fn trainer_can_see(
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    player_pos: Vec2,
    range: f32,
    fov_degrees: f32,
) -> bool {
    let to_player = player_pos.sub(trainer_pos);
    let dist = to_player.norm();
    if dist > range {
        return false;
    }
    if dist < 1e-6 {
        return true;
    }
    let cos_half_fov = (fov_degrees * 0.5 * PI / 180.0).cos();
    let cos_angle = trainer_dir.normalize().dot(to_player.normalize());
    cos_angle >= cos_half_fov
}

// ==========================================
// UJI UNIT (Jalankan cargo test)
// ==========================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dot_and_norm() {
        let u = Vec2::new(3.0, 4.0);
        let v = Vec2::new(-4.0, 3.0);
        assert!((u.norm() - 5.0).abs() < 1e-4);
        assert!(u.dot(v).abs() < 1e-4); // Ortogonal
        assert_eq!(Vec2::new(0.0, 0.0).normalize(), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_projection_and_slide() {
        let vel = Vec2::new(2.0, 3.0);
        let wall_normal = Vec2::new(1.0, 0.0);
        let proj = vel.project_onto(wall_normal);
        assert!((proj.x - 2.0).abs() < 1e-4 && proj.y.abs() < 1e-4);

        let slide = vel.slide_along_wall(wall_normal);
        assert!(slide.x.abs() < 1e-4 && (slide.y - 3.0).abs() < 1e-4);
        assert_eq!(vel.project_onto(Vec2::new(0.0, 0.0)), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_trainer_los() {
        let t_pos = Vec2::new(100.0, 100.0);
        let t_dir = Vec2::new(-1.0, 0.0); // Menghadap kiri
        assert!(trainer_can_see(t_pos, t_dir, Vec2::new(60.0, 100.0), 70.0, 60.0));
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(140.0, 100.0), 70.0, 60.0)); // Di belakang
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(20.0, 100.0), 70.0, 60.0)); // Terlalu jauh
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(100.0, 60.0), 70.0, 60.0)); // Di luar FOV
    }
}
