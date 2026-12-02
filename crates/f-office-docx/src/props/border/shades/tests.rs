//! Tests of the shades of the bands of a 3-D border style.

use super::{Hls, relief_shades};
use crate::props::Color;
use f_office_paint::Rgb;

/// FNV-1a 64-bit regression digests of the 240-step HLS relief-band rule across every non-black,
/// non-white RGB color, one per red value (over the light, middle, and dark band RGB triples in
/// ascending green then blue order).
const BAND_DIGESTS: [u64; 256] = [
    0xf317_b08c_c38c_4c72,
    0x5fbf_ce7c_063b_edf6,
    0xe30d_3d4c_1af5_ee56,
    0xc320_1ff6_8c08_61ce,
    0x049f_6bd8_53f5_f3a0,
    0xb433_6d3e_db56_a32f,
    0x3daf_ed97_fe93_f535,
    0x719a_88d6_73c6_42fa,
    0x64cc_b621_59bf_0add,
    0xe7e0_2ba6_c6f7_61f3,
    0x1f2c_5193_db21_0792,
    0x3608_b7db_b351_65e9,
    0x5d87_b947_ed01_72e7,
    0xca8c_e4ea_4126_9621,
    0xfab7_7d8d_e43a_6c00,
    0x1544_502a_5c6a_fb1a,
    0x50ee_9d60_d13e_d9e2,
    0xa24a_2397_2d99_72ae,
    0x28f2_c847_0db2_1fbc,
    0x6f84_52a9_cb11_2fd2,
    0xf160_0956_c16f_7653,
    0x42f4_c48d_228c_ea53,
    0xf3f2_8fa6_bd35_1ee1,
    0x0d46_2fb5_540b_c970,
    0x11de_0ad0_8b92_0488,
    0xbed4_dbe1_f963_f282,
    0x8255_55d4_7cc0_c61c,
    0x7dc5_3343_5f41_5a1a,
    0xf2c8_aa91_4926_579b,
    0x84d7_d3b5_e483_770a,
    0x182a_ba88_49c5_576e,
    0xd954_86ee_76d0_4b0f,
    0xabb6_adb6_84f7_c0c1,
    0x25b0_e79d_9f69_ec01,
    0x907d_a31b_a034_4710,
    0xb905_abf6_d882_d427,
    0x75e0_1e7a_6614_5ec7,
    0x6967_95b1_bd54_3284,
    0xeb0c_2aad_80d3_4631,
    0x37ee_0426_706c_3868,
    0xae3b_7542_cf9b_92be,
    0x1d10_a155_4ed1_fff4,
    0xfc75_7127_56dc_f376,
    0xbce4_d42b_811c_70e1,
    0x8c0a_45d4_8e77_0038,
    0x83ee_e78e_5029_3f0d,
    0x830d_e628_2235_4d1b,
    0x2bce_f8b4_cb04_9d39,
    0x6509_7ce2_b59f_8620,
    0xf2cb_75b8_b8cf_d1e9,
    0x56ad_f8c6_d3fa_70e7,
    0x331b_612e_01ff_a107,
    0x5586_0b0c_21ac_02b3,
    0x8ba3_5562_e2e8_032b,
    0x932a_90d0_4a11_bcfb,
    0xa6b5_0ea5_5d0a_67c8,
    0x3c54_b03b_9a05_12e4,
    0xe2bc_8081_aba3_eb25,
    0x6564_d067_604e_4112,
    0x45df_f30a_d5a8_0657,
    0x9684_8b94_3589_f461,
    0x0bfc_ed0f_6f7e_e267,
    0x22b3_8736_2416_1d4e,
    0x58c1_55db_339d_58f1,
    0xe348_9bce_91e1_757e,
    0x4756_e79b_5aa2_20c6,
    0xd663_7b60_3799_146a,
    0xac2d_6364_a7bf_d189,
    0x192c_2f60_1d6f_ba43,
    0x831a_efad_7cae_2712,
    0xf1d2_7bbf_3eff_fffb,
    0x5b02_44f8_e95d_c3b0,
    0x3fb6_c121_ee7c_4174,
    0x1600_0309_a2b1_6ed2,
    0x0c4e_3b87_9b05_7a24,
    0xe1d3_fcce_ab4d_276d,
    0x6468_1843_a273_d6bb,
    0x3877_b9a1_dc07_1081,
    0x5f82_cf48_6af4_27a2,
    0x6205_1473_412e_dcaa,
    0xb67f_d2bc_b85f_17ea,
    0x081b_f753_9dcc_aa74,
    0x5097_9854_cfdd_7257,
    0xf4d5_feb3_11b0_4ab6,
    0x8ea7_843c_98f1_ee41,
    0x34a4_0d17_fb88_9489,
    0x4fa2_ae55_d5dc_6319,
    0x2793_6486_abe9_5ff4,
    0xfe0d_69a4_5d0f_3437,
    0x758a_7499_e6a0_b7e2,
    0xc3c3_9fe3_4740_b496,
    0x3131_15d0_6e2b_0932,
    0xca0e_b7ce_fc93_7252,
    0xf18a_6d41_984d_3c64,
    0x73a9_a1bf_8db0_ac19,
    0x454e_00bc_ae52_d103,
    0xab7c_e413_d77a_7b36,
    0x05cf_8e1b_9ac0_a34b,
    0xd243_0fc1_1f76_e661,
    0x6338_87dc_4694_b1d5,
    0xfe86_67ec_b026_3982,
    0x5259_12ee_db13_1663,
    0xe94d_c6d2_ce77_25ab,
    0xefe0_68a3_8063_c7f5,
    0x6471_862b_64b6_0116,
    0x5d0d_de08_533e_6af0,
    0xe832_6f68_7d81_7a44,
    0x8034_8bd3_bd79_7ad1,
    0xbe20_615e_516b_c882,
    0xf09a_d84a_b38d_3223,
    0x577f_b42c_6e30_5563,
    0xbf95_ae96_a9af_f537,
    0xb5cc_c465_fb59_fcf7,
    0xfc5f_15cc_bd8d_1dd0,
    0x6be4_995a_31f1_5562,
    0xc172_4d1f_26ba_f12a,
    0xc867_2636_2479_205e,
    0x60b9_293c_95a6_9bbb,
    0xbf2c_631c_7cce_5d2f,
    0x5c4e_7667_be13_bcdf,
    0xe161_0a6b_64a9_c3f7,
    0xf3bb_bb43_ec9f_e7d9,
    0xbfc8_b7ad_3f10_e36e,
    0x21a5_3af1_5cd6_c79d,
    0x3f8b_7492_283f_7c0a,
    0x993b_4b6a_c564_1a37,
    0x76cc_8551_afee_894f,
    0x80f9_062c_549f_570d,
    0x7b31_7ab6_dda3_9478,
    0xa40e_818c_5415_51da,
    0xdf79_e858_655b_cfde,
    0xfbf6_d3b5_37db_9e4a,
    0x8178_0b1a_3841_7965,
    0x68ac_89d7_a52a_8847,
    0xf34b_2500_9eaf_dd9e,
    0x5aa0_8738_0a2c_c496,
    0x046d_74f6_5062_ad19,
    0x72e2_635b_1f86_1993,
    0x777e_49b3_3efb_d75c,
    0xd0d6_6276_1a28_bf37,
    0x7cf3_5ade_3dc3_42d4,
    0x3ab7_11f1_2b04_8743,
    0x7ca9_4b96_80b5_35bb,
    0x853a_3c5a_d3c8_5eb9,
    0x075e_1a42_386f_f274,
    0x102b_65cd_00fd_2170,
    0x9387_7df8_bc4b_2694,
    0x2086_6d0e_896d_1b76,
    0xf131_bde3_63e5_ccc1,
    0x6e12_6f7d_6d88_2700,
    0xf563_1d38_4159_ea4b,
    0xe09c_b7c2_3076_5557,
    0x942a_b9b2_64aa_f478,
    0xd44f_ce14_cd7d_ce3c,
    0xda35_9520_bca6_d55e,
    0x1044_ea17_d9e8_7b78,
    0x1003_33b5_0f6e_e9a7,
    0xab54_9c66_6da9_1296,
    0x218c_28e5_83d7_8e7f,
    0xc9a7_87c9_ed59_c9d3,
    0xaada_fb02_65c9_2d3c,
    0x3477_a852_444a_c9d6,
    0x3971_3cb6_5541_91c5,
    0x3b65_735d_a9bb_d6c8,
    0xc3fb_a3a8_637b_2f05,
    0x1398_23de_1719_38ac,
    0x7e2a_01d9_5852_de96,
    0x104d_3920_4895_0e00,
    0x4760_192c_7df2_34b0,
    0xf76d_d144_956a_1bac,
    0xad08_1e04_47ea_e5c8,
    0x4184_6a1c_47af_d47b,
    0x21ff_35aa_ad48_c8b8,
    0x380a_ef53_cc36_6ff3,
    0x1815_99e9_3892_873f,
    0x79e0_7c6d_3e9a_372f,
    0x04df_3983_a745_b8e0,
    0x0e58_c7a2_4f51_afe0,
    0xb009_9390_34df_dc44,
    0xd4bc_41b8_3986_21ef,
    0x7fad_0170_1e34_3c7e,
    0x6cd5_4702_1c65_044b,
    0x7029_1edf_6fae_286c,
    0x2ca4_d45b_51be_586a,
    0x9713_36f1_7c65_f1dc,
    0x797e_003d_6e82_7826,
    0xf786_0aa9_31cf_0aa5,
    0x014a_74aa_4d84_9fa3,
    0x6540_31ce_c6d6_0b19,
    0x9e61_c0b8_8e54_4612,
    0x0a70_de9a_1c3f_92c7,
    0x8b2c_c36b_897b_c9b3,
    0x4a46_d39c_c7f1_f1b6,
    0x85e7_f5bf_ddc0_8bef,
    0x6aa2_c22f_e6d7_5d20,
    0xa48d_0dca_00b9_fba0,
    0xa1ff_bb84_42ce_009d,
    0x0d97_a774_0e8c_239f,
    0x0a24_3d09_e379_d7f2,
    0xdf46_dc2c_ff90_dcf4,
    0x0448_f0f4_ac21_c639,
    0xab94_1800_5366_bfd8,
    0x4f98_353b_e17a_a764,
    0x47dc_4b35_a869_474c,
    0xc00a_91ba_2c38_41b2,
    0x73fc_099a_0cd5_5f39,
    0x2ca1_0704_f0d4_f5f1,
    0xd7c0_ba12_2881_c771,
    0x912b_323a_4ee7_5d01,
    0xd160_9737_b216_4f3f,
    0xc384_165c_cf1d_80f1,
    0x1093_7306_1675_efbc,
    0xf709_9caf_9f2d_9e19,
    0x7546_2763_7109_b7e6,
    0x197e_825b_d541_ffb8,
    0xc38c_286a_7328_1f7f,
    0xd349_dc80_fb7f_5e97,
    0xbad9_12f0_99bd_eab0,
    0xba01_bb9b_f9cc_0796,
    0xa0d9_bb6b_b1b9_379e,
    0xbd79_a545_7241_50fd,
    0x80c4_b21a_ab1e_ff8f,
    0x0295_4d60_b79e_c6a1,
    0xdea3_d90f_b348_83b8,
    0xd617_1f3b_90e4_554a,
    0x37b5_0933_5ca1_950c,
    0xb43a_0a3f_534f_32f5,
    0x96a6_7f7f_4be6_c6a1,
    0xfe9a_73c2_a8ea_658e,
    0xe489_a2db_6d3a_ac0d,
    0x9199_3ea6_87af_c155,
    0x5e4c_cc12_7f3b_f11a,
    0x7f39_aa04_35b9_f0f8,
    0x3e84_c1d0_2dc1_0a3b,
    0xc162_2bd6_d1fe_fabb,
    0xd03d_2792_4c4c_6a53,
    0xf1cd_c42b_0972_db8b,
    0x5c32_f0b8_2fb1_0046,
    0x19fc_6c2c_6b98_035a,
    0x4182_a045_d47b_240d,
    0xec04_a6e5_cce9_06c0,
    0xd72f_52d2_64a1_a71c,
    0xd2af_813a_bd54_21c7,
    0xa6f1_c62f_bc49_0e42,
    0xfb52_ec8a_1952_bb37,
    0x4a3d_0f47_153c_3d4c,
    0x8489_fa50_707b_642a,
    0x3f0d_596e_e4e3_dbb9,
    0x80c0_78c3_be7b_af41,
    0xbf5c_e4ff_5c53_9066,
    0x1ce0_f499_fd0f_9163,
    0xe48a_3dad_e89a_2e5b,
    0x1271_a166_e96f_8793,
    0xd633_2c77_ab02_7342,
    0xf2ff_9d2e_850b_8cb2,
    0x46ac_7860_92a1_3397,
];

/// The FNV-1a digest of the bands of the colors of the red value `red`, as [`BAND_DIGESTS`]
/// holds them.
fn band_digest(red: u8) -> u64 {
    let mut digest: u64 = 0xcbf2_9ce4_8422_2325;
    for green in 0..=u8::MAX {
        for blue in 0..=u8::MAX {
            let channels = [red, green, blue];
            if channels == [0; 3] || channels == [u8::MAX; 3] {
                continue;
            }
            for band in relief_shades(Color::Rgb(channels)) {
                for byte in [band.r, band.g, band.b] {
                    digest ^= u64::from(byte);
                    digest = digest.wrapping_mul(0x0100_0000_01b3);
                }
            }
        }
    }
    digest
}

/// Red-value stride checked by [`matches_relief_band_digests_across_rgb_cube`]: every seventeenth
/// value from 0 to 255, keeping the test fast in debug builds.
const CHECKED_REDS: usize = 17;

#[test]
fn matches_relief_band_digests_across_rgb_cube() {
    let wrong: Vec<u8> = (0..=u8::MAX)
        .step_by(CHECKED_REDS)
        .filter(|&red| BAND_DIGESTS.get(usize::from(red)) != Some(&band_digest(red)))
        .collect();
    assert!(
        wrong.is_empty(),
        "the bands differ at the red values {wrong:?}"
    );
}

#[test]
fn reads_a_color_on_the_step_scale_and_back() {
    let hls = |hue, lightness, saturation| Hls {
        hue,
        lightness,
        saturation,
    };
    // A dark blue, a pale orange and a gray, with their hue, lightness and saturation.
    assert_eq!(Hls::of([0x1F, 0x49, 0x7D]), hls(142, 73, 145));
    assert_eq!(Hls::of([0xF7, 0x96, 0x46]), hls(18, 149, 220));
    assert_eq!(Hls::of([0x80; 3]).lightness, 120);
    assert_eq!(Hls::of([0x80; 3]).saturation, 0);
    // A half of a step rounds up: the blue of the lightness 20 has 42.5 of its channel.
    assert_eq!(hls(160, 20, 240).channels(), [0, 0, 43]);
    // A gray's channel is its lightness rounded down: 64.8 at the lightness 61.
    assert_eq!(hls(0, 61, 0).channels(), [64; 3]);
}

#[test]
fn makes_the_middle_band_the_mean_of_two_shades() {
    let shades = |channels| relief_shades(Color::Rgb(channels));
    let rgb = |r, g, b| Rgb { r, g, b };
    // A full red of the lightness 168: the two shades lie on both sides of half, and their mean
    // has less of the color than the middle lightness would give it.
    assert_eq!(shades([0xFF, 0x66, 0x66])[1], rgb(200, 9, 9));
    // A blue whose two shades are 43 and 170: the half rounds up.
    assert_eq!(shades([0, 0, 0xFF])[1], rgb(0, 0, 107));
    // A dark gray, whose darker shade stops at black.
    let gray = |value| rgb(value, value, value);
    assert_eq!(shades([0x10; 3]), [gray(100), gray(29), gray(15)]);
    // A gray whose darker shade lies 31 below the middle lightness.
    assert_eq!(shades([0x16; 3])[1], gray(32));
}
