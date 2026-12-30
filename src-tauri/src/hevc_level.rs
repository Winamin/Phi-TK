//! The one HEVC level table.
//!
//! `StdVideoH265LevelIdc` enum values (1.0 = 0 … 6.2 = 12) are ordered, so
//! the selected level is clamped directly against the device's
//! `max_level_idc`.  Limits are Annex A Tables A.8 and A.9 at the 60 fps
//! ceiling the rest of the pipeline paces at.

pub fn hevc_level_idx(width: u32, height: u32) -> u32 {
    let luma_ps = width as u64 * height as u64;
    let luma_sr = luma_ps * 60;
    // (StdVideoH265LevelIdc, MaxLumaPs, MaxLumaSr)
    const LEVELS: &[(u32, u64, u64)] = &[
        (0, 36_864, 552_960),            // 1.0
        (1, 122_880, 3_686_400),         // 2.0
        (2, 245_760, 7_372_800),         // 2.1
        (3, 552_960, 16_588_800),        // 3.0
        (4, 983_040, 33_177_600),        // 3.1
        (5, 2_228_224, 66_846_720),      // 4.0
        (6, 2_228_224, 133_693_440),     // 4.1
        (7, 8_912_896, 267_386_880),     // 5.0
        (8, 8_912_896, 534_773_760),     // 5.1
        (9, 8_912_896, 1_069_547_520),   // 5.2
        (10, 35_651_584, 1_069_547_520), // 6.0
        (11, 35_651_584, 2_139_095_040), // 6.1
        (12, 35_651_584, 4_278_190_080), // 6.2
    ];
    for &(level, max_luma_ps, max_luma_sr) in LEVELS {
        let max_side = ((8 * max_luma_ps) as f64).sqrt() as u64;
        if luma_ps <= max_luma_ps
            && width as u64 <= max_side
            && height as u64 <= max_side
            && luma_sr <= max_luma_sr
        {
            return level;
        }
    }
    12
}

#[cfg(test)]
mod tests {
    use super::hevc_level_idx;

    #[test]
    fn level_matches_tables_a8_a9_at_60fps() {
        assert_eq!(hevc_level_idx(426, 240), 2); // 2.1
        assert_eq!(hevc_level_idx(1280, 720), 5); // 4.0
        assert_eq!(hevc_level_idx(1920, 1080), 6); // 4.1
        assert_eq!(hevc_level_idx(2560, 1440), 7); // 5.0
        assert_eq!(hevc_level_idx(3840, 2160), 8); // 5.1
        assert_eq!(hevc_level_idx(7680, 4320), 11); // 6.1
        assert_eq!(hevc_level_idx(8192, 4352), 11); // 6.1
        assert_eq!(hevc_level_idx(16384, 8704), 12); // 6.2
    }
}
