use crate::linalg::Vec2;

/// Matriks 2×2 dengan vektor a dan b sebagai kolom.
pub fn determinant(_a: Vec2, _b: Vec2) -> f32 {
    todo!("Hitung determinan matriks dengan a dan b sebagai kolom")
}

/// Dua kolom membentang R² jika determinannya tidak mendekati nol.
pub fn spans_plane(_a: Vec2, _b: Vec2) -> bool {
    todo!("Periksa apakah nilai mutlak determinan lebih besar dari 1e-6")
}

/// Koordinat target dalam basis terurut (a, b).
pub fn coordinates_in_basis(_a: Vec2, _b: Vec2, _target: Vec2) -> Option<Vec2> {
    todo!("Kembalikan None jika kolom dependen, atau selesaikan Bc = target")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependent_vectors_do_not_span_the_plane() {
        let a = Vec2::new(2.0, -1.0);
        let b = Vec2::new(6.0, -3.0);
        assert_eq!(determinant(a, b), 0.0);
        assert!(!spans_plane(a, b));
        assert_eq!(coordinates_in_basis(a, b, Vec2::new(5.0, 1.0)), None);
        assert!(!spans_plane(Vec2::new(1.0, 0.0), Vec2::new(1.0, 5e-7)));
    }

    #[test]
    fn coordinates_follow_the_column_order() {
        let a = Vec2::new(2.0, 1.0);
        let b = Vec2::new(3.0, 2.0);
        let target = Vec2::new(5.0, 1.0);
        assert_eq!(determinant(a, b), 1.0);
        assert!(spans_plane(a, b));
        assert_eq!(
            coordinates_in_basis(a, b, target),
            Some(Vec2::new(7.0, -3.0))
        );
        assert_eq!(
            coordinates_in_basis(b, a, target),
            Some(Vec2::new(-3.0, 7.0))
        );
        assert_eq!(
            coordinates_in_basis(
                Vec2::new(2.0, 0.0),
                Vec2::new(0.0, 4.0),
                Vec2::new(1.0, -3.0)
            ),
            Some(Vec2::new(0.5, -0.75)),
        );
    }
}
