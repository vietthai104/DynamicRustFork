//! Zodiac glass themes.
//!
//! A zodiac theme is a glass preset (stored in `Config::glass_preset`) that recolors the
//! Liquid Glass capsule body and rim and sets a matching accent color. Album-art tint
//! (Ambient Glow) still mixes in, but only lightly, so the sign stays recognizable.
//!
//! Adding a sign = one `ZodiacTheme` entry in `THEMES` + its i18n label.

pub type Rgb = (f32, f32, f32);

pub struct ZodiacTheme {
    /// Preset id persisted in config.json (`glass_preset`).
    pub id: &'static str,
    /// Fire / Earth / Air / Water. Shared look-and-feel hooks key off this later.
    #[allow(dead_code)]
    pub element: Element,
    /// Glass body gradient: lit top edge, deep core, warm bottom bounce.
    pub top: Rgb,
    pub mid: Rgb,
    pub bot: Rgb,
    /// Light color used for sheen, caustics and rim refraction.
    pub glow: Rgb,
    /// Accent applied to sliders, spectrum and highlights when the theme is picked.
    pub accent: &'static str,
    /// The sign's constellation, drawn faintly inside the expanded island.
    pub constellation: Constellation,
}

/// Stars in a unit box: x in 0..=1 (east on the left, as on a sky chart),
/// y in 0..=`aspect`, plus apparent magnitude (lower = brighter = bigger dot).
pub struct Constellation {
    pub aspect: f32,
    pub stars: &'static [(f32, f32, f32)],
    pub lines: &'static [(usize, usize)],
}

impl Constellation {
    /// Fits the figure into a box centered on (`cx`, `cy`) with at most `max_w` × `max_h`,
    /// returning star positions and core radii in the same units.
    pub fn fit(&self, cx: f32, cy: f32, max_w: f32, max_h: f32) -> Vec<(f32, f32, f32)> {
        let w = max_w.min(max_h / self.aspect).max(0.0);
        let h = w * self.aspect;
        let (x0, y0) = (cx - w * 0.5, cy - h * 0.5);
        self.stars
            .iter()
            .map(|&(x, y, mag)| {
                // mag 1.3 (Regulus) -> 2.2, mag 4 -> ~1.0
                let r = (2.8 - mag * 0.45).clamp(0.9, 2.3);
                (x0 + x * w, y0 + y * w, r)
            })
            .collect()
    }
}

// Aries: 41 Ari, Hamal, Sheratan, Mesarthim.
const ARIES_STARS: [(f32, f32, f32); 4] = [
    (0.000, 0.000, 3.6),
    (0.758, 0.295, 2.0),
    (0.980, 0.500, 2.6),
    (1.000, 0.620, 3.9),
];
const ARIES_LINES: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 3)];

// Leo: the Sickle (Regulus, Eta, Algieba, Adhafera, Rasalas, Epsilon)
// and the hindquarters (Zosma, Chertan, Denebola).
const LEO_STARS: [(f32, f32, f32); 9] = [
    (0.817, 0.482, 1.35), // 0 Regulus
    (0.826, 0.317, 3.5),  // 1 Eta
    (0.723, 0.212, 2.0),  // 2 Algieba
    (0.750, 0.089, 3.4),  // 3 Adhafera
    (0.944, 0.000, 3.9),  // 4 Rasalas
    (1.000, 0.077, 3.0),  // 5 Epsilon
    (0.283, 0.188, 2.6),  // 6 Zosma
    (0.282, 0.363, 3.3),  // 7 Chertan
    (0.000, 0.393, 2.1),  // 8 Denebola
];
const LEO_LINES: [(usize, usize); 10] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 4),
    (4, 5),
    (2, 6),
    (6, 8),
    (8, 7),
    (7, 0),
    (6, 7),
];

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Element {
    Fire,
    Earth,
    Air,
    Water,
}

/// How much album-art color leaks into a zodiac glass when Ambient Glow is on.
pub const ART_MIX: f32 = 0.30;

pub const THEMES: [ZodiacTheme; 2] = [
    // Aries — cardinal fire: ember red, oxblood core, hot coral light.
    ZodiacTheme {
        id: "aries",
        element: Element::Fire,
        top: (0.62, 0.15, 0.10),
        mid: (0.20, 0.035, 0.045),
        bot: (0.48, 0.10, 0.06),
        glow: (1.00, 0.40, 0.26),
        accent: "#ff5a3c",
        constellation: Constellation {
            aspect: 0.62,
            stars: &ARIES_STARS,
            lines: &ARIES_LINES,
        },
    },
    // Leo — fixed fire: solar gold, burnt-umber core, warm amber light.
    ZodiacTheme {
        id: "leo",
        element: Element::Fire,
        top: (0.80, 0.56, 0.14),
        mid: (0.24, 0.15, 0.03),
        bot: (0.62, 0.40, 0.08),
        glow: (1.00, 0.78, 0.30),
        accent: "#f5b301",
        constellation: Constellation {
            aspect: 0.482,
            stars: &LEO_STARS,
            lines: &LEO_LINES,
        },
    },
];

pub fn theme(preset: &str) -> Option<(usize, &'static ZodiacTheme)> {
    THEMES.iter().enumerate().find(|(_, t)| t.id == preset)
}

/// Glow color after lightly blending in the album-art tint (if any).
pub fn blended_glow(t: &ZodiacTheme, art: Option<Rgb>) -> Rgb {
    match art {
        Some(a) => lerp(t.glow, a, ART_MIX),
        None => t.glow,
    }
}

pub fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    (
        (a.0 + (b.0 - a.0) * t).clamp(0.0, 1.0),
        (a.1 + (b.1 - a.1) * t).clamp(0.0, 1.0),
        (a.2 + (b.2 - a.2) * t).clamp(0.0, 1.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_and_ids_are_unique() {
        assert!(theme("aries").is_some());
        assert!(theme("leo").is_some());
        assert!(theme("liquid").is_none());
        for (i, a) in THEMES.iter().enumerate() {
            for b in &THEMES[i + 1..] {
                assert_ne!(a.id, b.id);
            }
            assert_eq!(a.accent.len(), 7);
        }
    }

    #[test]
    fn constellations_are_well_formed_and_fit() {
        for t in &THEMES {
            let c = &t.constellation;
            for &(x, y, _) in c.stars {
                assert!((0.0..=1.0).contains(&x) && (0.0..=c.aspect + 1e-3).contains(&y));
            }
            for &(a, b) in c.lines {
                assert!(a < c.stars.len() && b < c.stars.len() && a != b);
            }
            let pts = c.fit(100.0, 50.0, 80.0, 30.0);
            for &(x, y, _) in &pts {
                assert!((60.0..=140.0).contains(&x) && (35.0..=65.0).contains(&y));
            }
        }
    }

    #[test]
    fn art_mix_keeps_sign_dominant() {
        let (_, t) = theme("aries").unwrap();
        let g = blended_glow(t, Some((0.0, 0.0, 1.0)));
        assert!(g.0 > g.2, "red must still dominate a blue album tint");
    }
}
