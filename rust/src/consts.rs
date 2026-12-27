use godot::prelude::*;
use crate::gd::*;

pub fn QUAT_BONE_MAP() -> V { gd_dict(vec![(V::from(r##"pelvis"##), V::from(r##"DEF-hips"##)), (V::from(r##"spine_01"##), V::from(r##"DEF-spine.001"##)), (V::from(r##"spine_02"##), V::from(r##"DEF-spine.002"##)), (V::from(r##"spine_03"##), V::from(r##"DEF-spine.003"##)), (V::from(r##"neck_01"##), V::from(r##"DEF-neck"##)), (V::from(r##"Head"##), V::from(r##"DEF-head"##)), (V::from(r##"clavicle_l"##), V::from(r##"DEF-shoulder.L"##)), (V::from(r##"upperarm_l"##), V::from(r##"DEF-upper_arm.L"##)), (V::from(r##"lowerarm_l"##), V::from(r##"DEF-forearm.L"##)), (V::from(r##"hand_l"##), V::from(r##"DEF-hand.L"##)), (V::from(r##"clavicle_r"##), V::from(r##"DEF-shoulder.R"##)), (V::from(r##"upperarm_r"##), V::from(r##"DEF-upper_arm.R"##)), (V::from(r##"lowerarm_r"##), V::from(r##"DEF-forearm.R"##)), (V::from(r##"hand_r"##), V::from(r##"DEF-hand.R"##)), (V::from(r##"thigh_l"##), V::from(r##"DEF-thigh.L"##)), (V::from(r##"calf_l"##), V::from(r##"DEF-shin.L"##)), (V::from(r##"foot_l"##), V::from(r##"DEF-foot.L"##)), (V::from(r##"ball_l"##), V::from(r##"DEF-toe.L"##)), (V::from(r##"thigh_r"##), V::from(r##"DEF-thigh.R"##)), (V::from(r##"calf_r"##), V::from(r##"DEF-shin.R"##)), (V::from(r##"foot_r"##), V::from(r##"DEF-foot.R"##)), (V::from(r##"ball_r"##), V::from(r##"DEF-toe.R"##)), (V::from(r##"index_01_l"##), V::from(r##"DEF-f_index.01.L"##)), (V::from(r##"index_02_l"##), V::from(r##"DEF-f_index.02.L"##)), (V::from(r##"index_03_l"##), V::from(r##"DEF-f_index.03.L"##)), (V::from(r##"middle_01_l"##), V::from(r##"DEF-f_middle.01.L"##)), (V::from(r##"middle_02_l"##), V::from(r##"DEF-f_middle.02.L"##)), (V::from(r##"middle_03_l"##), V::from(r##"DEF-f_middle.03.L"##)), (V::from(r##"pinky_01_l"##), V::from(r##"DEF-f_pinky.01.L"##)), (V::from(r##"pinky_02_l"##), V::from(r##"DEF-f_pinky.02.L"##)), (V::from(r##"pinky_03_l"##), V::from(r##"DEF-f_pinky.03.L"##)), (V::from(r##"ring_01_l"##), V::from(r##"DEF-f_ring.01.L"##)), (V::from(r##"ring_02_l"##), V::from(r##"DEF-f_ring.02.L"##)), (V::from(r##"ring_03_l"##), V::from(r##"DEF-f_ring.03.L"##)), (V::from(r##"thumb_01_l"##), V::from(r##"DEF-thumb.01.L"##)), (V::from(r##"thumb_02_l"##), V::from(r##"DEF-thumb.02.L"##)), (V::from(r##"thumb_03_l"##), V::from(r##"DEF-thumb.03.L"##)), (V::from(r##"index_01_r"##), V::from(r##"DEF-f_index.01.R"##)), (V::from(r##"index_02_r"##), V::from(r##"DEF-f_index.02.R"##)), (V::from(r##"index_03_r"##), V::from(r##"DEF-f_index.03.R"##)), (V::from(r##"middle_01_r"##), V::from(r##"DEF-f_middle.01.R"##)), (V::from(r##"middle_02_r"##), V::from(r##"DEF-f_middle.02.R"##)), (V::from(r##"middle_03_r"##), V::from(r##"DEF-f_middle.03.R"##)), (V::from(r##"pinky_01_r"##), V::from(r##"DEF-f_pinky.01.R"##)), (V::from(r##"pinky_02_r"##), V::from(r##"DEF-f_pinky.02.R"##)), (V::from(r##"pinky_03_r"##), V::from(r##"DEF-f_pinky.03.R"##)), (V::from(r##"ring_01_r"##), V::from(r##"DEF-f_ring.01.R"##)), (V::from(r##"ring_02_r"##), V::from(r##"DEF-f_ring.02.R"##)), (V::from(r##"ring_03_r"##), V::from(r##"DEF-f_ring.03.R"##)), (V::from(r##"thumb_01_r"##), V::from(r##"DEF-thumb.01.R"##)), (V::from(r##"thumb_02_r"##), V::from(r##"DEF-thumb.02.R"##)), (V::from(r##"thumb_03_r"##), V::from(r##"DEF-thumb.03.R"##))]) }
pub fn QUAT_HAIR() -> V { gd_dict(vec![(V::from(r##"male"##), V::array(vec![V::from(r##"Hair_SimpleParted"##), V::from(r##"Hair_Buzzed"##), V::from(r##"Hair_Beard"##), V::from(r##"Hair_SimpleParted"##)])), (V::from(r##"female"##), V::array(vec![V::from(r##"Hair_Long"##), V::from(r##"Hair_Buns"##), V::from(r##"Hair_BuzzedFemale"##), V::from(r##"Hair_Long"##)]))]) }
pub fn PLATFORM_Y() -> V { V::from(3.2f64) }
pub fn CAR_OFFSETS() -> V { V::array(vec![V::from(6.0), V::from(3.6), V::from(1.2), V::from(-1.2), V::from(-3.6), V::from(-6.0)]) }
pub fn SEAT_X() -> V { V::array(vec![V::from(-0.36), V::from(0.36)]) }
pub fn BAR_CLOSED() -> V { V::from(0.0f64) }
pub fn BAR_OPEN() -> V { V::from(-1.05f64) }
pub fn BAR_TOOTH() -> V { V::from(0.105f64) }
pub fn BIKE_POS() -> V { V::from(Vector3::new(gd_f32(10.95), gd_f32(PLATFORM_Y()), gd_f32(2.6))) }
pub fn LIFT_SPEED() -> V { V::from(2.0f64) }
pub fn MASH_WINDOW() -> V { V::from(0.45f64) }
pub fn GOODS_CATALOG() -> V { V::array(vec![gd_dict(vec![(V::from(r##"id"##), V::from(r##"keyholder"##)), (V::from(r##"name"##), V::from(r##"遺跡キーホルダー"##)), (V::from(r##"en"##), V::from(r##"Ruins keyholder"##)), (V::from(r##"base"##), V::from(20i64)), (V::from(r##"pop"##), V::from(1.00f64))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"hat"##)), (V::from(r##"name"##), V::from(r##"探検帽子"##)), (V::from(r##"en"##), V::from(r##"Explorer hat"##)), (V::from(r##"base"##), V::from(35i64)), (V::from(r##"pop"##), V::from(0.80f64))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"model"##)), (V::from(r##"name"##), V::from(r##"トロッコ模型"##)), (V::from(r##"en"##), V::from(r##"Trolley model"##)), (V::from(r##"base"##), V::from(60i64)), (V::from(r##"pop"##), V::from(0.55f64))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"plush"##)), (V::from(r##"name"##), V::from(r##"石像ぬいぐるみ"##)), (V::from(r##"en"##), V::from(r##"Statue plush"##)), (V::from(r##"base"##), V::from(45i64)), (V::from(r##"pop"##), V::from(0.70f64))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"map"##)), (V::from(r##"name"##), V::from(r##"探検マップ"##)), (V::from(r##"en"##), V::from(r##"Expedition map"##)), (V::from(r##"base"##), V::from(15i64)), (V::from(r##"pop"##), V::from(1.15f64))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"coin"##)), (V::from(r##"name"##), V::from(r##"黄金コインチョコ"##)), (V::from(r##"en"##), V::from(r##"Gold coin chocolate"##)), (V::from(r##"base"##), V::from(10i64)), (V::from(r##"pop"##), V::from(1.30f64))])]) }
pub fn UNLATCH_CHANCE() -> V { V::from(0.30f64) }
pub fn UNLATCH_ANGLE() -> V { V::from(-0.30f64) }
pub fn PREFAB_PRICES() -> V { V::array(vec![V::from(0), V::from(4500), V::from(6500), V::from(14000), V::from(30000), V::from(60000)]) }
pub fn PREFAB_GIMMICKS() -> V { V::array(vec![V::array(vec![]), V::array(vec![]), V::array(vec![V::from(r##"ヘリックス"##)]), V::array(vec![V::from(r##"ループ"##), V::from(r##"コークスクリュー"##)]), V::array(vec![V::from(r##"インメルマン"##), V::from(r##"ゼロGロール"##)]), V::array(vec![V::from(r##"コブラロール"##), V::from(r##"ランチ"##)])]) }
pub fn DECOR_LV_PRICES() -> V { V::array(vec![V::from(1000), V::from(2500), V::from(5000)]) }
pub fn CAR_COLORS() -> V { V::array(vec![V::from(Color::from_rgb(gd_f32(0.62), gd_f32(0.44), gd_f32(0.26))), V::from(Color::from_rgb(gd_f32(0.72), gd_f32(0.20), gd_f32(0.18))), V::from(Color::from_rgb(gd_f32(0.20), gd_f32(0.42), gd_f32(0.72))), V::from(Color::from_rgb(gd_f32(0.24), gd_f32(0.58), gd_f32(0.34))), V::from(Color::from_rgb(gd_f32(0.88), gd_f32(0.68), gd_f32(0.20))), V::from(Color::from_rgb(gd_f32(0.52), gd_f32(0.34), gd_f32(0.68))), V::from(Color::from_rgb(gd_f32(0.88), gd_f32(0.52), gd_f32(0.62))), V::from(Color::from_rgb(gd_f32(0.90), gd_f32(0.88), gd_f32(0.84)))]) }
pub fn CAR_COLOR_NAMES() -> V { V::array(vec![V::from("木肌"), V::from("赤"), V::from("青"), V::from("緑"), V::from("黄"), V::from("紫"), V::from("桃"), V::from("白")]) }
pub fn NAME_PRESETS() -> V { V::array(vec![V::from(r##"遺跡探検トロッコ"##), V::from(r##"神殿トロッコ"##), V::from(r##"ジャングル探検号"##), V::from(r##"黄金遺跡号"##), V::from(r##"石像トロッコ"##), V::from(r##"探検トロッコ"##), V::from(r##"遺跡急行"##), V::from(r##"トロッコ探検隊"##)]) }
pub fn C2_OFFSET() -> V { V::from(Vector3::new(gd_f32(56), gd_f32(0), gd_f32(-20))) }
pub fn STAFF_POSTS() -> V { V::array(vec![V::from("operator"), V::from("guide"), V::from("complaint"), V::from("cleaning"), V::from("shop"), V::from("maintenance")]) }
pub fn STAFF_POST_NAMES() -> V { gd_dict(vec![(V::from(r##"operator"##), V::from(r##"発車オペレーター"##)), (V::from(r##"guide"##), V::from(r##"案内係（自動案内）"##)), (V::from(r##"complaint"##), V::from(r##"クレーム対応"##)), (V::from(r##"cleaning"##), V::from(r##"清掃"##)), (V::from(r##"shop"##), V::from(r##"物販店員"##)), (V::from(r##"maintenance"##), V::from(r##"整備"##))]) }
pub fn STAFF_WAGES() -> V { gd_dict(vec![(V::from(1), V::from(150)), (V::from(2), V::from(250)), (V::from(3), V::from(400))]) }
pub fn GIMMICK_DEFS() -> V { V::array(vec![gd_dict(vec![(V::from(r##"id"##), V::from(r##"airtime"##)), (V::from(r##"ja"##), V::from(r##"エアタイムヒル"##)), (V::from(r##"en"##), V::from(r##"Airtime hill"##)), (V::from(r##"lv"##), V::from(1i64)), (V::from(r##"fee"##), V::from(800i64)), (V::from(r##"kind"##), V::from(r##"hill"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"helix"##)), (V::from(r##"ja"##), V::from(r##"ヘリックス"##)), (V::from(r##"en"##), V::from(r##"Helix"##)), (V::from(r##"lv"##), V::from(1i64)), (V::from(r##"fee"##), V::from(1500i64)), (V::from(r##"kind"##), V::from(r##"helix"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"overbank"##)), (V::from(r##"ja"##), V::from(r##"オーバーバンクドターン"##)), (V::from(r##"en"##), V::from(r##"Overbanked turn"##)), (V::from(r##"lv"##), V::from(1i64)), (V::from(r##"fee"##), V::from(1200i64)), (V::from(r##"kind"##), V::from(r##"overbank"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"tunnel"##)), (V::from(r##"ja"##), V::from(r##"トンネル"##)), (V::from(r##"en"##), V::from(r##"Tunnel"##)), (V::from(r##"lv"##), V::from(1i64)), (V::from(r##"fee"##), V::from(2000i64)), (V::from(r##"kind"##), V::from(r##"tunnel"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"loop"##)), (V::from(r##"ja"##), V::from(r##"バーティカルループ"##)), (V::from(r##"en"##), V::from(r##"Vertical loop"##)), (V::from(r##"lv"##), V::from(2i64)), (V::from(r##"fee"##), V::from(3000i64)), (V::from(r##"kind"##), V::from(r##"loop"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"corkscrew"##)), (V::from(r##"ja"##), V::from(r##"コークスクリュー"##)), (V::from(r##"en"##), V::from(r##"Corkscrew"##)), (V::from(r##"lv"##), V::from(2i64)), (V::from(r##"fee"##), V::from(2500i64)), (V::from(r##"kind"##), V::from(r##"corkscrew"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"zero_g"##)), (V::from(r##"ja"##), V::from(r##"ゼロGロール"##)), (V::from(r##"en"##), V::from(r##"Zero-G roll"##)), (V::from(r##"lv"##), V::from(3i64)), (V::from(r##"fee"##), V::from(3500i64)), (V::from(r##"kind"##), V::from(r##"roll"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"heartline"##)), (V::from(r##"ja"##), V::from(r##"ハートラインロール"##)), (V::from(r##"en"##), V::from(r##"Heartline roll"##)), (V::from(r##"lv"##), V::from(3i64)), (V::from(r##"fee"##), V::from(3000i64)), (V::from(r##"kind"##), V::from(r##"roll"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"immelmann"##)), (V::from(r##"ja"##), V::from(r##"インメルマン"##)), (V::from(r##"en"##), V::from(r##"Immelmann"##)), (V::from(r##"lv"##), V::from(4i64)), (V::from(r##"fee"##), V::from(4000i64)), (V::from(r##"kind"##), V::from(r##"immelmann"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"dive_loop"##)), (V::from(r##"ja"##), V::from(r##"ダイブループ"##)), (V::from(r##"en"##), V::from(r##"Dive loop"##)), (V::from(r##"lv"##), V::from(4i64)), (V::from(r##"fee"##), V::from(4000i64)), (V::from(r##"kind"##), V::from(r##"dive_loop"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"cobra"##)), (V::from(r##"ja"##), V::from(r##"コブラロール"##)), (V::from(r##"en"##), V::from(r##"Cobra roll"##)), (V::from(r##"lv"##), V::from(5i64)), (V::from(r##"fee"##), V::from(8000i64)), (V::from(r##"kind"##), V::from(r##"cobra"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"batwing"##)), (V::from(r##"ja"##), V::from(r##"バットウィング"##)), (V::from(r##"en"##), V::from(r##"Batwing"##)), (V::from(r##"lv"##), V::from(5i64)), (V::from(r##"fee"##), V::from(8000i64)), (V::from(r##"kind"##), V::from(r##"cobra"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"stall"##)), (V::from(r##"ja"##), V::from(r##"ゼロGストール"##)), (V::from(r##"en"##), V::from(r##"Zero-G stall"##)), (V::from(r##"lv"##), V::from(6i64)), (V::from(r##"fee"##), V::from(5000i64)), (V::from(r##"kind"##), V::from(r##"stall"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"cutback"##)), (V::from(r##"ja"##), V::from(r##"カットバック"##)), (V::from(r##"en"##), V::from(r##"Cutback"##)), (V::from(r##"lv"##), V::from(6i64)), (V::from(r##"fee"##), V::from(3500i64)), (V::from(r##"kind"##), V::from(r##"cutback"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"lsm"##)), (V::from(r##"ja"##), V::from(r##"LSMランチ"##)), (V::from(r##"en"##), V::from(r##"LSM launch"##)), (V::from(r##"lv"##), V::from(7i64)), (V::from(r##"fee"##), V::from(12000i64)), (V::from(r##"kind"##), V::from(r##"launch"##)), (V::from(r##"steel"##), V::from(true)), (V::from(r##"speed"##), V::from(15.0f64))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"multi_launch"##)), (V::from(r##"ja"##), V::from(r##"マルチランチ"##)), (V::from(r##"en"##), V::from(r##"Multi-launch"##)), (V::from(r##"lv"##), V::from(7i64)), (V::from(r##"fee"##), V::from(6000i64)), (V::from(r##"kind"##), V::from(r##"launch"##)), (V::from(r##"steel"##), V::from(true)), (V::from(r##"speed"##), V::from(14.0f64))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"dive_drop"##)), (V::from(r##"ja"##), V::from(r##"ダイブドロップ"##)), (V::from(r##"en"##), V::from(r##"Dive drop"##)), (V::from(r##"lv"##), V::from(8i64)), (V::from(r##"fee"##), V::from(6000i64)), (V::from(r##"kind"##), V::from(r##"dive_drop"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"pretzel"##)), (V::from(r##"ja"##), V::from(r##"プレッツェルループ"##)), (V::from(r##"en"##), V::from(r##"Pretzel loop"##)), (V::from(r##"lv"##), V::from(8i64)), (V::from(r##"fee"##), V::from(10000i64)), (V::from(r##"kind"##), V::from(r##"pretzel"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"hydraulic"##)), (V::from(r##"ja"##), V::from(r##"ハイドロリックランチ"##)), (V::from(r##"en"##), V::from(r##"Hydraulic launch"##)), (V::from(r##"lv"##), V::from(9i64)), (V::from(r##"fee"##), V::from(15000i64)), (V::from(r##"kind"##), V::from(r##"launch"##)), (V::from(r##"steel"##), V::from(true)), (V::from(r##"speed"##), V::from(18.0f64))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"spinning"##)), (V::from(r##"ja"##), V::from(r##"スピニングカー"##)), (V::from(r##"en"##), V::from(r##"Spinning car"##)), (V::from(r##"lv"##), V::from(9i64)), (V::from(r##"fee"##), V::from(5000i64)), (V::from(r##"kind"##), V::from(r##"spin"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"interlocking"##)), (V::from(r##"ja"##), V::from(r##"インタロックループ"##)), (V::from(r##"en"##), V::from(r##"Interlocking loops"##)), (V::from(r##"lv"##), V::from(10i64)), (V::from(r##"fee"##), V::from(9000i64)), (V::from(r##"kind"##), V::from(r##"interlocking"##)), (V::from(r##"steel"##), V::from(true))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"splashdown"##)), (V::from(r##"ja"##), V::from(r##"スプラッシュダウン"##)), (V::from(r##"en"##), V::from(r##"Splashdown"##)), (V::from(r##"lv"##), V::from(10i64)), (V::from(r##"fee"##), V::from(3000i64)), (V::from(r##"kind"##), V::from(r##"splash"##)), (V::from(r##"steel"##), V::from(true))])]) }
pub fn TERRAIN_X0() -> V { V::from(-26.0f64) }
pub fn TERRAIN_Z0() -> V { V::from(-42.0f64) }
pub fn TERRAIN_CELL() -> V { V::from(2.0f64) }
pub fn TERRAIN_NX() -> V { V::from(53i64) }
pub fn TERRAIN_NZ() -> V { V::from(36i64) }
pub fn PERSONALITIES() -> V { gd_dict(vec![(V::from(r##"thrill"##), gd_dict(vec![(V::from(r##"ja"##), V::from(r##"スリル好き"##)), (V::from(r##"en"##), V::from(r##"thrill-seeker"##)), (V::from(r##"weight"##), V::from(18.0f64)), (V::from(r##"patience"##), V::from(0.92f64)), (V::from(r##"priority"##), V::from(1.35f64)), (V::from(r##"goods"##), V::from(0.85f64)), (V::from(r##"photo"##), V::from(1.25f64)), (V::from(r##"review"##), V::from(1.25f64)), (V::from(r##"reride"##), V::from(1.65f64)), (V::from(r##"other"##), V::from(1.25f64)), (V::from(r##"stroll"##), V::from(0.55f64))])), (V::from(r##"scared"##), gd_dict(vec![(V::from(r##"ja"##), V::from(r##"怖がり"##)), (V::from(r##"en"##), V::from(r##"nervous rider"##)), (V::from(r##"weight"##), V::from(14.0f64)), (V::from(r##"patience"##), V::from(1.18f64)), (V::from(r##"priority"##), V::from(0.55f64)), (V::from(r##"goods"##), V::from(1.05f64)), (V::from(r##"photo"##), V::from(0.75f64)), (V::from(r##"review"##), V::from(1.10f64)), (V::from(r##"reride"##), V::from(0.35f64)), (V::from(r##"other"##), V::from(0.45f64)), (V::from(r##"stroll"##), V::from(1.25f64))])), (V::from(r##"impatient"##), gd_dict(vec![(V::from(r##"ja"##), V::from(r##"せっかち"##)), (V::from(r##"en"##), V::from(r##"impatient"##)), (V::from(r##"weight"##), V::from(16.0f64)), (V::from(r##"patience"##), V::from(0.52f64)), (V::from(r##"priority"##), V::from(2.15f64)), (V::from(r##"goods"##), V::from(0.75f64)), (V::from(r##"photo"##), V::from(0.80f64)), (V::from(r##"review"##), V::from(1.45f64)), (V::from(r##"reride"##), V::from(0.80f64)), (V::from(r##"other"##), V::from(1.55f64)), (V::from(r##"stroll"##), V::from(0.35f64))])), (V::from(r##"relaxed"##), gd_dict(vec![(V::from(r##"ja"##), V::from(r##"のんびり"##)), (V::from(r##"en"##), V::from(r##"easy-going"##)), (V::from(r##"weight"##), V::from(18.0f64)), (V::from(r##"patience"##), V::from(1.55f64)), (V::from(r##"priority"##), V::from(0.45f64)), (V::from(r##"goods"##), V::from(1.10f64)), (V::from(r##"photo"##), V::from(1.00f64)), (V::from(r##"review"##), V::from(0.75f64)), (V::from(r##"reride"##), V::from(0.75f64)), (V::from(r##"other"##), V::from(0.80f64)), (V::from(r##"stroll"##), V::from(1.75f64))])), (V::from(r##"photo"##), gd_dict(vec![(V::from(r##"ja"##), V::from(r##"写真好き"##)), (V::from(r##"en"##), V::from(r##"photo lover"##)), (V::from(r##"weight"##), V::from(16.0f64)), (V::from(r##"patience"##), V::from(1.08f64)), (V::from(r##"priority"##), V::from(0.85f64)), (V::from(r##"goods"##), V::from(0.90f64)), (V::from(r##"photo"##), V::from(2.35f64)), (V::from(r##"review"##), V::from(1.55f64)), (V::from(r##"reride"##), V::from(0.95f64)), (V::from(r##"other"##), V::from(1.05f64)), (V::from(r##"stroll"##), V::from(1.35f64))])), (V::from(r##"shopper"##), gd_dict(vec![(V::from(r##"ja"##), V::from(r##"買い物好き"##)), (V::from(r##"en"##), V::from(r##"shopper"##)), (V::from(r##"weight"##), V::from(18.0f64)), (V::from(r##"patience"##), V::from(1.05f64)), (V::from(r##"priority"##), V::from(0.90f64)), (V::from(r##"goods"##), V::from(2.25f64)), (V::from(r##"photo"##), V::from(1.10f64)), (V::from(r##"review"##), V::from(1.15f64)), (V::from(r##"reride"##), V::from(0.70f64)), (V::from(r##"other"##), V::from(0.95f64)), (V::from(r##"stroll"##), V::from(1.45f64))]))]) }
pub fn REP_THRESHOLDS() -> V { V::array(vec![V::from(0), V::from(80), V::from(220), V::from(420), V::from(700), V::from(1100), V::from(1650), V::from(2300), V::from(3100), V::from(4000)]) }
pub fn PACE_PRICE_MULT() -> V { V::from(17i64) }
pub fn REP_PACE() -> V { V::from(0.15f64) }
pub fn CAR_NOTCH_SILL_Y() -> V { V::from(-0.26f64) }
pub fn CAR_NOTCH_Z() -> V { V::from(0.32f64) }
pub fn CAR_NOTCH_HALF() -> V { V::from(0.36f64) }
pub fn PANEL_POS() -> V { V::from(Vector3::new(gd_f32(8.6), gd_f32(PLATFORM_Y()), gd_f32(2.6))) }
pub fn MERGE_QUEUE_D() -> V { V::from(55.4f64) }
pub fn MERGE_FASTPASS_D() -> V { V::from(27.1f64) }
pub fn GROUND_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform float tile_m = 3.0;
uniform float tile_aspect = 1.0;
uniform vec4 tint : source_color = vec4(1.0);
uniform float normal_strength = 1.0;
uniform float rough_mul = 1.0;
uniform float macro_strength = 0.42;
uniform float blend_strength = 0.68;
uniform float alpha = 1.0;
uniform vec4 season_color : source_color = vec4(1.0);
uniform float season_mix = 0.0;
// winter snow cover (batch 45): the same drift / blue-hollow /
// trampled-lane / crystal-glint field as the snow patches
// (SNOW_SHADER, same world coordinates so the two align), laid
// over the grass with wind-scoured patches where dormant grass
// still shows through. snow_amount is 0 outside winter, so the
// other seasons are untouched; sun_dir / sparkle / shade follow
// the day cycle and weather in _update_daylight.
uniform float snow_amount = 0.0;
// paths (batch 46): dirt / gravel / cobble / paving take a thinner
// cover than grass (snow_cover_scale), with extra snow held in the
// joints and crevices where the AO map runs dark (snow_joint), and
// the uncovered surface reads frozen-damp instead of summer-brown
// (snow_uncovered_tint). Grass keeps the batch-45 defaults.
uniform float snow_cover_scale = 1.0;
uniform float snow_cover_bias = 0.0;
uniform float snow_joint = 0.0;
uniform vec3 snow_uncovered_tint : source_color = vec3(0.88, 0.86, 0.60);
uniform float snow_uncovered_mix = 0.55;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
// distance haze (batch 66): the ground plane's far edge used to
// end in a hard straight line against the sky (depth fog barely
// touches this shader), so the surface itself melts into the
// horizon haze colour with camera distance, warm toward the
// sun's azimuth at sunset like the sky shader's band
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 70.0;
uniform float haze_end = 240.0;
varying vec3 wpos;
varying vec3 wnormal;
float g_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float g_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(g_hash12(i), g_hash12(i + vec2(1, 0)), f.x),
			mix(g_hash12(i + vec2(0, 1)), g_hash12(i + vec2(1, 1)), f.x), f.y);
}
float g_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * g_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float g_snow_height(vec2 p) {
	return g_fbm(p * 0.55) * 0.75 + g_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec2 uv = vec2(wpos.x / (tile_m * tile_aspect), wpos.z / tile_m);
	mat2 rot = mat2(vec2(0.8, -0.6), vec2(0.6, 0.8));
	vec2 uv2 = rot * vec2(wpos.x / (tile_m * tile_aspect * 2.7),
			wpos.z / (tile_m * 2.7)) + vec2(0.43, 0.71);
	float macro = texture(macro_tex, wpos.xz / 27.0).r;
	float macro2 = texture(macro_tex, wpos.xz / 8.5 + vec2(0.37, 0.13)).r;
	float b = smoothstep(0.32, 0.68, macro) * blend_strength;
	vec3 alb = mix(texture(albedo_tex, uv).rgb,
			texture(albedo_tex, uv2).rgb, b);
	alb *= tint.rgb;
	alb *= mix(1.0 - macro_strength, 1.0 + macro_strength * 0.55, macro2);
	alb *= mix(0.70, 1.0, clamp(wnormal.y, 0.0, 1.0));
	// seasonal recolour (grass): blend toward a flat season colour while
	// keeping the texture luminance variation, so winter reads as snow
	// cover and autumn as dry grass instead of tinted green
	float lum = dot(alb, vec3(0.299, 0.587, 0.114));
	alb = mix(alb, season_color.rgb * (0.35 + lum * 1.4), season_mix);
	// winter: lay the snow field over the (already snow-tinted)
	// grass. Coverage follows the drift noise, so hollows and
	// lee sides bury deep while wind-scoured rises keep pale
	// dormant grass poking through; trampled lanes and footprint
	// ovals use the snow patches' own world-space pattern.
	float snow_cover = 0.0;
	float snow_crust = 0.0;
	float snow_foot = 0.0;
	vec3 snow_dn = vec3(0.0, 1.0, 0.0);
	float snow_top = smoothstep(0.30, 0.78, wnormal.y);
	if (snow_amount > 0.001) {
		vec2 sp = wpos.xz;
		float drift = g_fbm(sp * 0.55);
		float grain = g_vnoise(sp * 22.0 + 4.7);
		float trample = g_fbm(vec2(sp.x * 0.38, sp.y * 1.35) + 7.7);
		float packed = smoothstep(0.56, 0.80, trample);
		float row = floor(sp.y / 0.62);
		float fx = sp.x + mod(row, 2.0) * 0.17;
		vec2 fcell = vec2(floor(fx / 0.34), row);
		vec2 flocal = vec2(fract(fx / 0.34) - 0.5,
				fract(sp.y / 0.62) - 0.5);
		float fell = length(flocal * vec2(1.9, 1.0));
		snow_foot = (1.0 - smoothstep(0.16, 0.30, fell))
				* step(0.42, g_hash12(fcell * 1.37 + 3.1))
				* (0.25 + 0.75 * packed);
		float e = 0.07;
		float h0 = g_snow_height(sp);
		float hx = g_snow_height(sp + vec2(e, 0.0));
		float hz = g_snow_height(sp + vec2(0.0, e));
		snow_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 snow_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n);
		snow_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		snow_alb = mix(snow_alb, shade_tint * 0.50, hollow * 0.45);
		snow_alb = mix(snow_alb, vec3(0.32, 0.39, 0.52), packed * 0.50);
		snow_alb = mix(snow_alb, shade_tint * 0.44, snow_foot * 0.55);
		snow_crust = smoothstep(0.58, 0.82, g_fbm(sp * 0.9 + 31.0));
		// coverage: deep in the drifts, scoured thin on the rises
		// (macro2 breaks the field into park-scale patches); the
		// grass texture luminance still freckles through thin snow
		float cover_field = drift * 0.72 + macro2 * 0.38
				+ (lum - 0.35) * 0.18 + snow_cover_bias;
		// joints / crevices (dark AO, dark mortar) hold snow even
		// where the walked surface is swept thin; trampled lanes
		// wear through on paths, footprint hollows keep theirs
		float ao_v = mix(texture(ao_tex, uv).r,
				texture(ao_tex, uv2).r, b);
		float joint = max(smoothstep(0.72, 0.30, ao_v),
				smoothstep(0.34, 0.16, lum) * 0.8);
		float joint_snow = joint * snow_joint
				* (0.45 + 0.55 * drift_n);
		snow_cover = snow_amount * snow_top * clamp(
				smoothstep(0.30, 0.58, cover_field)
				* snow_cover_scale + joint_snow
				+ snow_foot * 0.30 * snow_joint, 0.0, 1.0);
		snow_cover *= 1.0 - packed * 0.30 * snow_joint;
		// uncovered grass reads dormant straw-green, not mint;
		// uncovered paths read frozen-damp (per-material tint)
		alb = mix(alb, alb * snow_uncovered_tint,
				snow_amount * (1.0 - snow_cover)
				* snow_uncovered_mix);
		alb = mix(alb, snow_alb, snow_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	ALPHA = alpha * COLOR.a;
	vec3 n1 = texture(normal_tex, uv).rgb * 2.0 - 1.0;
	vec3 n2 = texture(normal_tex, uv2).rgb * 2.0 - 1.0;
	n2.xy = rot * n2.xy;
	vec3 n = normalize(mix(n1, n2, b));
	NORMAL_MAP = n * 0.5 + 0.5;
	NORMAL_MAP_DEPTH = normal_strength * clamp(wnormal.y, 0.0, 1.0)
			* (1.0 - snow_cover * 0.85);
	ROUGHNESS = clamp(mix(texture(roughness_tex, uv).r,
			texture(roughness_tex, uv2).r, b) * rough_mul, 0.05, 1.0);
	AO = mix(texture(ao_tex, uv).r, texture(ao_tex, uv2).r, b);
	AO_LIGHT_AFFECT = 0.55;
	SPECULAR = 0.32;
	if (snow_amount > 0.001 && snow_joint > 0.001) {
		// swept path surface stays frozen-damp: slight sheen
		// where the snow has worn off the stone
		float damp = snow_joint * (1.0 - snow_cover) * snow_top;
		ROUGHNESS = mix(ROUGHNESS, ROUGHNESS * 0.78, damp * 0.6);
		SPECULAR = mix(SPECULAR, 0.45, damp * 0.5);
	}
	if (snow_cover > 0.001) {
		// drift normal takes over from the grass normal, icy
		// crust shines, fresh snow stays matte, and sparse
		// crystal cells glint toward the sun (batch 44 field)
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * snow_dn),
				snow_cover * snow_top));
		ROUGHNESS = mix(ROUGHNESS,
				mix(0.68, 0.38, snow_crust) + snow_foot * 0.15,
				snow_cover);
		SPECULAR = mix(SPECULAR, 0.42, snow_cover);
		BACKLIGHT = shade_tint * 0.14 * snow_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = g_hash12(cell);
		vec3 facet = normalize(snow_dn + vec3(
				g_hash12(cell + 17.0) - 0.5,
				g_hash12(cell + 29.0) - 0.5,
				g_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * snow_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
	// distance haze melt (batch 66, see uniforms): emission
	// carries the haze colour so the far ground matches the
	// sky's horizon band even when the lit surface is dark
	float cam_dist = length(wpos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist), 1.35);
	if (haze_f > 0.001) {
		vec2 to_frag = wpos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f * 0.92);
		EMISSION += haze * haze_energy * haze_f * 0.35;
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		NORMAL_MAP_DEPTH *= 1.0 - haze_f;
	}
}
"##) }
pub fn FOLIAGE_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec3 season_color : source_color = vec3(1.0);
uniform float season_mix = 0.0;
uniform float uv_scale = 3.0;
uniform vec2 uv_offset = vec2(0.0);
uniform float normal_strength = 0.75;
uniform float backlight_strength = 0.30;
uniform float world_uv = 0.0;
// distance haze (batch 67): aerial perspective matching the
// ground melt (batch 66) so distant buildings / trees stop
// floating saturated over the hazed ground; warm toward the
// sun's azimuth at sunset, driven from _update_daylight
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 1.0;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);

varying vec3 wpos;
varying vec3 wnormal;
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	// leaf-mass surfaces project in world space (uv_scale = tile metres)
	// so leaves keep real size on boxes/spheres of any shape; canopy
	// cards keep their authored UVs
	vec2 uv = UV * uv_scale + uv_offset;
	if (world_uv > 0.5) {
		vec3 an = abs(wnormal);
		if (an.y >= an.x && an.y >= an.z) {
			uv = wpos.xz / uv_scale;
		} else if (an.x >= an.z) {
			uv = wpos.zy / uv_scale;
		} else {
			uv = wpos.xy / uv_scale;
		}
		uv += uv_offset;
	}
	vec4 tex = texture(albedo_tex, uv);
	vec3 alb = tex.rgb * tint;
	float macro = texture(macro_tex, wpos.xz / 9.0 + wpos.yy / 13.0).r;
	alb *= mix(0.80, 1.14, macro);
	float lum = dot(alb, vec3(0.299, 0.587, 0.114));
	alb = mix(alb, season_color * (0.30 + lum * 1.55), season_mix);
	ALBEDO = alb * COLOR.rgb;
	ALPHA = tex.a;
	ALPHA_SCISSOR_THRESHOLD = 0.42;
	vec3 n = texture(normal_tex, uv).rgb * 2.0 - 1.0;
	NORMAL_MAP = n * 0.5 + 0.5;
	NORMAL_MAP_DEPTH = normal_strength;
	ROUGHNESS = clamp(texture(roughness_tex, uv).r, 0.55, 1.0);
	SPECULAR = 0.28;
	BACKLIGHT = alb * backlight_strength;
	// distance haze melt (batch 67, see uniforms)
	float cam_dist = length(wpos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = wpos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		BACKLIGHT *= 1.0 - haze_f;
		NORMAL_MAP_DEPTH *= 1.0 - haze_f;
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn PALM_FROND_SHADER() -> V { V::from(r##"
shader_type spatial;
render_mode cull_disabled;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec3 season_color : source_color = vec3(1.0);
uniform float season_mix = 0.0;
uniform float normal_strength = 0.5;
uniform float backlight_strength = 0.5;
// distance haze (batch 67): aerial perspective matching the
// ground melt (batch 66) so distant buildings / trees stop
// floating saturated over the hazed ground; warm toward the
// sun's azimuth at sunset, driven from _update_daylight
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 1.0;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);

varying vec3 wpos;
float hash1(float n) {
	return fract(sin(n * 127.1) * 43758.5453);
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
void fragment() {
	float u = UV.x;
	float dv = UV.y - 0.5;
	float ad = abs(dv);
	// leaflet strips angled toward the tip, counted along the rachis
	float lc = (u - 0.16 * ad) * 26.0;
	float k = floor(lc);
	float f = fract(lc);
	float h = hash1(k + (dv > 0.0 ? 17.0 : 0.0));
	float h2 = hash1(k * 1.7 + (dv > 0.0 ? 41.0 : 3.0));
	// frond outline: bare petiole, widest a third out, pointed tip;
	// per-leaflet length jitter makes the edge ragged, a few broken
	float prof = pow(sin(3.14159 * clamp((u - 0.02) / 0.98, 0.0, 1.0)), 0.60);
	float halfw = 0.5 * prof * mix(0.80, 1.0, h);
	if (h > 0.96) {
		halfw *= 0.45;
	}
	float edge = ad / max(halfw, 0.001);
	// leaflet width: broad at the rachis, pointed at its own tip
	float duty = mix(0.74, 0.28, smoothstep(0.35, 1.0, edge));
	duty *= mix(1.0, 0.72, smoothstep(0.72, 1.0, u));
	// close the slits with distance (no mipmapped procedural alpha)
	float far = smoothstep(16.0, 40.0, length(VERTEX));
	duty = mix(duty, 1.05, far);
	float aa = fwidth(lc) * 0.8 + 0.015;
	float leaflet = (1.0 - smoothstep(duty - aa, duty + aa, f))
		* (1.0 - smoothstep(0.96, 1.0, edge));
	// rachis: solid tapered centre rib, bare at the petiole
	float rw = mix(0.020, 0.004, u);
	float rachis = 1.0 - smoothstep(rw, rw + 0.007, ad);
	float alpha = max(leaflet, rachis);
	if (alpha < 0.5) {
		discard;
	}
	vec2 guv = vec2(u * 2.6, UV.y * 1.4) + vec2(0.13, 0.47);
	vec3 alb = texture(albedo_tex, guv).rgb * tint;
	// leaflet centre vein lighter, per-leaflet value variation,
	// shaded base to sunlit, slightly dry tip
	float vein = 1.0 - abs(clamp(f / max(duty, 0.05), 0.0, 1.0) - 0.5) * 2.0;
	alb *= mix(0.80, 1.10, vein) * mix(0.86, 1.10, h2);
	alb *= mix(0.76, 1.08, u);
	alb = mix(alb, alb * vec3(1.16, 1.04, 0.70),
		smoothstep(0.80, 1.0, u) * 0.45);
	alb = mix(alb, vec3(0.40, 0.37, 0.19) * (0.6 + 0.4 * tint),
		rachis * 0.85);
	float macro = texture(macro_tex, wpos.xz / 9.0 + wpos.yy / 13.0).r;
	alb *= mix(0.82, 1.12, macro);
	float lum = dot(alb, vec3(0.299, 0.587, 0.114));
	alb = mix(alb, season_color * (0.30 + lum * 1.55), season_mix);
	ALBEDO = alb * COLOR.rgb;
	ALPHA = alpha;
	ALPHA_SCISSOR_THRESHOLD = 0.5;
	NORMAL_MAP = texture(normal_tex, guv).rgb;
	NORMAL_MAP_DEPTH = normal_strength;
	ROUGHNESS = clamp(texture(roughness_tex, guv).r, 0.55, 1.0);
	SPECULAR = 0.30;
	BACKLIGHT = alb * backlight_strength;
	// distance haze melt (batch 67, see uniforms)
	float cam_dist = length(wpos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = wpos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		BACKLIGHT *= 1.0 - haze_f;
		NORMAL_MAP_DEPTH *= 1.0 - haze_f;
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn BARK_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec2 uv_scale = vec2(1.0, 3.0);
uniform vec2 uv_offset = vec2(0.0);
uniform float normal_strength = 0.9;
// winter snow (batch 48): thin cap on the top of fence / queue
// rails and post caps; arch logs and sign posts joined via
// dedicated variants in batch 51 (snow_strength stays 0 for
// trunks and the distant wooden coaster, snow_amount 0 outside
// winter). Same world-space
// drift / glint field as the ground snow (batches 44-47); sun_dir /
// sparkle / shade follow the day cycle in _update_daylight.
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.0;
uniform float snow_top_lo = 0.68;
uniform float snow_top_hi = 0.95;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
// distance haze (batch 69): aerial perspective matching the
// ground / facades / leaves / skyline (batches 66-68), warm
// toward the sunset azimuth. haze_strength 0 = untouched, so
// near parts never wash out; only distant-attraction materials
// opt in via _haze_opt_in.
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 0.0;
varying vec3 wpos;
varying vec3 lnormal;
varying vec3 wnormal;
float b_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float b_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(b_hash12(i), b_hash12(i + vec2(1, 0)), f.x),
			mix(b_hash12(i + vec2(0, 1)), b_hash12(i + vec2(1, 1)), f.x), f.y);
}
float b_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * b_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float b_snow_height(vec2 p) {
	return b_fbm(p * 0.55) * 0.75 + b_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	lnormal = NORMAL;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec2 uv = UV * uv_scale + uv_offset;
	vec3 alb = texture(albedo_tex, uv).rgb * tint;
	float macro = texture(macro_tex, wpos.xz / 7.0 + wpos.yy / 11.0).r;
	alb *= mix(0.82, 1.12, macro);
	// cut log ends: darken where the face points along the axis
	alb *= mix(1.0, 0.55, smoothstep(0.75, 0.98, abs(lnormal.y)));
	float bk_cover = 0.0;
	float bk_crust = 0.0;
	float bk_top = smoothstep(snow_top_lo, snow_top_hi, wnormal.y);
	vec3 bk_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// only the upward strip of a rail / the dome of a post cap
		// holds snow; bark grooves (dark AO) keep it longest
		vec2 sp = wpos.xz;
		float drift = b_fbm(sp * 0.55);
		float grain = b_vnoise(sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = b_snow_height(sp);
		float hx = b_snow_height(sp + vec2(e, 0.0));
		float hz = b_snow_height(sp + vec2(0.0, e));
		bk_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 bk_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n);
		bk_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		bk_alb = mix(bk_alb, shade_tint * 0.50, hollow * 0.45);
		bk_alb *= 1.16;
		bk_crust = smoothstep(0.58, 0.82, b_fbm(sp * 0.9 + 31.0));
		float groove = smoothstep(0.78, 0.38,
				texture(ao_tex, uv).r) * 0.55;
		float cap = 0.42 + smoothstep(0.30, 0.62,
				drift * 0.75 + macro * 0.35) * 0.53;
		bk_cover = snow_amount * snow_strength * bk_top * clamp(
				cap + groove * (0.55 + 0.45 * drift_n), 0.0, 1.0);
		// uncovered bark on top reads frozen-damp, not summer brown
		alb = mix(alb, alb * vec3(0.74, 0.78, 0.90),
				snow_amount * bk_top * (1.0 - bk_cover) * 0.50);
		alb = mix(alb, bk_alb, bk_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	NORMAL_MAP = texture(normal_tex, uv).rgb;
	NORMAL_MAP_DEPTH = normal_strength * (1.0 - bk_cover * 0.85);
	ROUGHNESS = clamp(texture(roughness_tex, uv).r, 0.6, 1.0);
	AO = texture(ao_tex, uv).r;
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = 0.25;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wears off the rail top
		float damp = bk_top * (1.0 - bk_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.55);
		SPECULAR = mix(SPECULAR, 0.55, damp * 0.6);
	}
	if (bk_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * bk_dn),
				bk_cover * bk_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, bk_crust),
				bk_cover);
		SPECULAR = mix(SPECULAR, 0.42, bk_cover);
		BACKLIGHT = shade_tint * 0.14 * bk_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = b_hash12(cell);
		vec3 facet = normalize(bk_dn + vec3(
				b_hash12(cell + 17.0) - 0.5,
				b_hash12(cell + 29.0) - 0.5,
				b_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * bk_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
	// distance haze melt (batch 69, see uniforms)
	float cam_dist = length(wpos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = wpos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		AO = mix(AO, 1.0, haze_f);
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		NORMAL_MAP_DEPTH *= 1.0 - haze_f;
		BACKLIGHT *= 1.0 - haze_f;
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn BAMBOO_ROPE_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float kind = 0.0;   // 0 bamboo, 1 rope
uniform float uv_mode = 0.0;  // 0 box/torus, 1 cylinder
uniform float normal_strength = 0.9;
uniform float rough_min = 0.45;
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.0;
uniform float snow_local = 0.0;
uniform vec2 snow_seed = vec2(0.0);
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 lpos;
varying vec3 lnormal;
float br_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float br_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(br_hash12(i), br_hash12(i + vec2(1, 0)), f.x),
			mix(br_hash12(i + vec2(0, 1)), br_hash12(i + vec2(1, 1)), f.x), f.y);
}
float br_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * br_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float br_snow_height(vec2 p) {
	return br_fbm(p * 0.55) * 0.75 + br_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	lpos = VERTEX;
	lnormal = NORMAL;
}
void fragment() {
	vec2 uv;
	if (kind < 0.5) {
		if (uv_mode > 0.5) {
			// pole: one culm strip wrapped around, nodes along axis
			uv = vec2(0.406 + UV.x * 0.047, UV.y * 1.15);
		} else {
			// box rail: metre UVs, U along the rail (tile = 1.3 m)
			uv = vec2(0.406 + UV.y / 1.3, UV.x / 1.3);
		}
	} else {
		if (uv_mode > 0.5) {
			// rope run: diagonal strands become a helical twist
			uv = vec2(UV.x * 0.30, UV.y * 7.0);
		} else {
			// torus coil: strands twist around the ring
			uv = vec2(UV.x * 10.0, UV.y * 0.30);
		}
	}
	vec3 alb = texture(albedo_tex, uv).rgb * tint;
	float macro = texture(macro_tex, wpos.xz / 5.0 + wpos.yy / 7.0).r;
	alb *= mix(0.86, 1.08, macro);
	if (kind < 0.5) {
		// dried bamboo: pull the photographed yellow toward tan
		float lum = dot(alb, vec3(0.299, 0.587, 0.114));
		alb = mix(alb, vec3(lum) * vec3(1.06, 0.98, 0.80), 0.38);
	}
	if (kind < 0.5 && uv_mode > 0.5) {
		// cut pole ends: pale hollow bamboo
		alb = mix(alb, vec3(0.80, 0.70, 0.47),
			smoothstep(0.80, 0.98, abs(lnormal.y)) * 0.85);
	}
	float br_cover = 0.0;
	float br_crust = 0.0;
	float br_top = 0.0;
	vec2 br_sp = vec2(0.0);
	vec3 br_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// drum rope wraps: snow glued in model space rides
		// around with the drum (batch 62)
		vec3 br_up = snow_local > 1.5 ? vec3(0.0, 0.0, -1.0)
				: vec3(0.0, 1.0, 0.0);
		vec3 br_tan = vec3(1.0, 0.0, 0.0);
		vec3 br_bit = snow_local > 1.5 ? vec3(0.0, 1.0, 0.0)
				: vec3(0.0, 0.0, 1.0);
		br_top = smoothstep(0.02, 0.50, dot(lnormal, br_up));
		br_sp = vec2(dot(lpos, br_tan), dot(lpos, br_bit)) * 2.6
				+ snow_seed;
		float drift = br_fbm(br_sp * 0.55);
		float grain = br_vnoise(br_sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = br_snow_height(br_sp);
		float hx = br_snow_height(br_sp + vec2(e, 0.0));
		float hz = br_snow_height(br_sp + vec2(0.0, e));
		vec3 br_dn_raw = normalize(vec3(
				-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		br_dn = normalize((MODEL_MATRIX * vec4(
				br_tan * br_dn_raw.x + br_up * br_dn_raw.y
				+ br_bit * br_dn_raw.z, 0.0)).xyz);
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 br_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n) * 1.14;
		br_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		br_alb = mix(br_alb, shade_tint * 0.50, hollow * 0.45);
		br_crust = smoothstep(0.58, 0.82,
				br_fbm(br_sp * 0.9 + 31.0));
		// snow lodges between the strands (dark AO); the haul
		// cable wears the crown thin, so the cap stays patchy
		float joint = smoothstep(0.78, 0.38,
				texture(ao_tex, uv).r) * 0.60;
		float board = 0.44 + smoothstep(0.30, 0.62,
				drift * 0.75 + macro * 0.35) * 0.48;
		br_cover = snow_amount * snow_strength * br_top * clamp(
				board + joint * (0.55 + 0.45 * drift_n), 0.0, 1.0);
		alb = mix(alb, alb * vec3(0.74, 0.78, 0.90),
				snow_amount * br_top * (1.0 - br_cover) * 0.50);
		alb = mix(alb, br_alb, br_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	NORMAL_MAP = texture(normal_tex, uv).rgb;
	NORMAL_MAP_DEPTH = normal_strength * (1.0 - br_cover * 0.85);
	ROUGHNESS = clamp(texture(roughness_tex, uv).r, rough_min, 1.0);
	AO = texture(ao_tex, uv).r;
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = 0.35;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		float damp = br_top * (1.0 - br_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.55);
		SPECULAR = mix(SPECULAR, 0.55, damp * 0.6);
	}
	if (br_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * br_dn),
				br_cover * br_top));
		ROUGHNESS = mix(ROUGHNESS,
				mix(0.68, 0.38, br_crust), br_cover);
		SPECULAR = mix(SPECULAR, 0.42, br_cover);
		BACKLIGHT = shade_tint * 0.14 * br_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(br_sp * 55.0);
		float hc = br_hash12(cell);
		vec3 facet = normalize(br_dn + vec3(
				br_hash12(cell + 17.0) - 0.5,
				br_hash12(cell + 29.0) - 0.5,
				br_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * br_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn LEATHER_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float tile_m = 0.45;
uniform float normal_strength = 0.9;
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.0;
uniform float snow_cover_floor = 0.65;
uniform float snow_local = 0.0;
uniform vec2 snow_seed = vec2(0.0);
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
// distance haze (batch 69): aerial perspective matching the
// ground / facades / leaves / skyline (batches 66-68), warm
// toward the sunset azimuth. haze_strength 0 = untouched, so
// near parts never wash out; only distant-attraction materials
// opt in via _haze_opt_in.
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 0.0;
varying vec3 lpos;
varying vec3 lnormal;
varying vec3 wnormal;
varying vec3 world_pos;
float lt_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float lt_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(lt_hash12(i), lt_hash12(i + vec2(1, 0)), f.x),
			mix(lt_hash12(i + vec2(0, 1)), lt_hash12(i + vec2(1, 1)), f.x), f.y);
}
float lt_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * lt_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float lt_snow_height(vec2 p) {
	return lt_fbm(p * 0.55) * 0.75 + lt_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	lpos = VERTEX;
	lnormal = NORMAL;
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
float seam_line(float c) {
	float d = abs(fract(c / 0.32) - 0.5) * 0.32;
	return 1.0 - smoothstep(0.004, 0.016, d);
}
float stitch_line(float c, float along) {
	float d = abs(abs(fract(c / 0.32) - 0.5) * 0.32 - 0.022);
	return (1.0 - smoothstep(0.003, 0.010, d))
			* step(0.40, fract(along / 0.042));
}
void fragment() {
	vec3 an = abs(lnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = lpos.zy / tile_m;
	vec2 uvy = lpos.xz / tile_m;
	vec2 uvz = lpos.xy / tile_m;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	alb *= tint;
	// hide tone variation + polished wear patches (seat centres,
	// grips): lighter colour, lower roughness where hands/riders rub
	float macro = texture(macro_tex, lpos.xz / 0.9 + lpos.yy / 1.7).r;
	float macro2 = texture(macro_tex, lpos.xy / 0.35 + vec2(0.41, 0.13)).r;
	alb *= mix(0.82, 1.10, macro) * mix(0.90, 1.06, macro2);
	float wear = smoothstep(0.55, 0.92, macro2);
	alb = mix(alb, alb * vec3(1.22, 1.14, 1.02), wear * 0.55);
	// stitched panels in the dominant projection plane
	vec2 pp = lpos.zy * blend.x + lpos.xz * blend.y + lpos.xy * blend.z;
	float seam = max(seam_line(pp.x), seam_line(pp.y));
	float stitch = max(stitch_line(pp.x, pp.y), stitch_line(pp.y, pp.x));
	alb *= 1.0 - seam * 0.42;
	alb = mix(alb, vec3(0.88, 0.78, 0.58), stitch * 0.45);
	// crease shading from the displacement-derived AO
	alb *= mix(0.72, 1.0, ao);
	// winter snow cap on upward faces (batches 57-60): drift
	// field shared with the ground snow, lodged in the stitched
	// seams / AO creases; bare hide reads frozen-damp. Static
	// parts sample it in world space; moving trolley parts
	// (snow_local > 0) sample it in model space so the pattern
	// rides with the car through curves and inversions.
	float lt_cover = 0.0;
	float lt_crust = 0.0;
	float lt_top = 0.0;
	vec3 lt_up = snow_local > 2.5 ? vec3(0.0, 0.0, -1.0)
			: snow_local > 1.5 ? vec3(1.0, 0.0, 0.0)
			: vec3(0.0, 1.0, 0.0);
	vec3 lt_tan = snow_local > 1.5 && snow_local < 2.5
			? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0);
	vec3 lt_bit = snow_local > 2.5 ? vec3(0.0, 1.0, 0.0)
			: vec3(0.0, 0.0, 1.0);
	vec2 lt_sp = snow_local > 0.5
			? vec2(dot(lpos, lt_tan), dot(lpos, lt_bit)) * 2.6
					+ snow_seed
			: world_pos.xz;
	vec3 lt_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		lt_top = smoothstep(0.35, 0.75, snow_local > 0.5
				? dot(lnormal, lt_up) : wnormal.y);
		float drift = lt_fbm(lt_sp * 0.55);
		float grain = lt_vnoise(lt_sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = lt_snow_height(lt_sp);
		float hx = lt_snow_height(lt_sp + vec2(e, 0.0));
		float hz = lt_snow_height(lt_sp + vec2(0.0, e));
		vec3 lt_dn_raw = normalize(vec3(
				-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		lt_dn = snow_local > 0.5
				? normalize((MODEL_MATRIX * vec4(
						lt_tan * lt_dn_raw.x
						+ lt_up * lt_dn_raw.y
						+ lt_bit * lt_dn_raw.z, 0.0)).xyz)
				: lt_dn_raw;
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 lt_alb = mix(vec3(0.29, 0.37, 0.52),
				vec3(0.47, 0.52, 0.60), drift_n) * 1.18;
		lt_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		lt_alb = mix(lt_alb, shade_tint * 0.55, hollow * 0.65);
		lt_crust = smoothstep(0.58, 0.82, lt_fbm(lt_sp * 0.9 + 31.0));
		float joint_snow = max(smoothstep(0.78, 0.38, ao),
				seam * 0.8) * 0.30;
		float board = snow_cover_floor + smoothstep(0.30, 0.58,
				drift * 0.80 + macro * 0.30)
				* (1.0 - snow_cover_floor);
		lt_cover = snow_amount * snow_strength * lt_top * clamp(
				board + joint_snow * (0.45 + 0.55 * drift_n),
				0.0, 1.0);
		alb = mix(alb, alb * vec3(0.72, 0.76, 0.88),
				snow_amount * lt_top * (1.0 - lt_cover) * 0.50);
		alb = mix(alb, lt_alb, lt_cover * 0.96);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(lnormal.x + 0.0001);
	float sy = sign(lnormal.y + 0.0001);
	float sz = sign(lnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 local_n = normalize(lnormal + (normalize(wn) - lnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * MODEL_MATRIX
			* vec4(local_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 1.05 - wear * 0.28 - stitch * 0.1,
			0.38, 0.92);
	AO = ao;
	AO_LIGHT_AFFECT = 0.45;
	SPECULAR = 0.42;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wore off the hide
		float damp = lt_top * (1.0 - lt_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.50);
		SPECULAR = mix(SPECULAR, 0.60, damp * 0.55);
	}
	if (lt_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * lt_dn),
				lt_cover * lt_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, lt_crust),
				lt_cover);
		SPECULAR = mix(SPECULAR, 0.42, lt_cover);
		BACKLIGHT = shade_tint * 0.14 * lt_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - world_pos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(lt_sp * 55.0);
		float hc = lt_hash12(cell);
		vec3 facet = normalize(lt_dn + vec3(
				lt_hash12(cell + 17.0) - 0.5,
				lt_hash12(cell + 29.0) - 0.5,
				lt_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * lt_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
	// distance haze melt (batch 69, see uniforms)
	float cam_dist = length(world_pos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = world_pos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		AO = mix(AO, 1.0, haze_f);
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		BACKLIGHT *= 1.0 - haze_f;
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn RUBBER_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float kind = 0.0;  // 0 generic black, 1 tire
uniform float tile_m = 0.24;
uniform float normal_strength = 0.85;
varying vec3 lpos;
varying vec3 lnormal;
void vertex() {
	lpos = VERTEX;
	lnormal = NORMAL;
}
void fragment() {
	vec3 an = abs(lnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = lpos.zy / tile_m;
	vec2 uvy = lpos.xz / tile_m;
	vec2 uvz = lpos.xy / tile_m;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	alb *= tint;
	float macro = texture(macro_tex, lpos.xz / 0.55 + lpos.yy / 0.9).r;
	float macro2 = texture(macro_tex, lpos.xy / 0.16 + vec2(0.37, 0.71)).r;
	alb *= mix(0.80, 1.12, macro) * mix(0.88, 1.08, macro2);
	float dust = smoothstep(0.58, 0.95, macro) * 0.20;
	float wear = smoothstep(0.62, 0.95, macro2);
	if (kind > 0.5) {
		// torus local space: ring in XZ, tube thickness along Y
		float rad = length(lpos.xz);
		float ang = atan(lpos.z, lpos.x);
		float tread_band = smoothstep(0.335, 0.365, rad)
				* (1.0 - smoothstep(0.040, 0.055, abs(lpos.y)));
		float chev = fract(ang * 6.6845 + abs(lpos.y) * 9.0);
		float groove = (1.0 - smoothstep(0.08, 0.22,
				abs(chev - 0.5))) * tread_band;
		float centre = tread_band
				* (1.0 - smoothstep(0.012, 0.030, abs(lpos.y)));
		alb *= 1.0 - groove * 0.45;
		dust += groove * (0.45 + 0.45 * macro);
		wear = max(wear * 0.5, centre * 0.8);
		// sidewall mould rings + faint raised dash ring
		float ring = 1.0 - smoothstep(0.002, 0.007,
				abs(rad - 0.352));
		float dash = step(0.55, fract(ang * 9.5493))
				* (1.0 - smoothstep(0.003, 0.009, abs(rad - 0.338)));
		float side = smoothstep(0.035, 0.052, abs(lpos.y));
		alb *= 1.0 - ring * side * 0.35;
		alb = mix(alb, alb * 1.7 + vec3(0.03), dash * side * 0.35);
		rough += groove * 0.18;
	}
	// tan dust settling on upward faces and in the tread grooves
	float up_dust = dust * (kind > 0.5 ? 1.0
			: 0.35 + 0.65 * clamp(lnormal.y, 0.0, 1.0));
	alb = mix(alb, vec3(0.40, 0.34, 0.26), clamp(up_dust, 0.0, 0.55));
	// scuffed / polished wear: lighter grey, smoother
	alb = mix(alb, alb * 1.65 + vec3(0.045), wear * 0.55);
	alb *= mix(0.70, 1.0, ao);
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(lnormal.x + 0.0001);
	float sy = sign(lnormal.y + 0.0001);
	float sz = sign(lnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 local_n = normalize(lnormal + (normalize(wn) - lnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * MODEL_MATRIX
			* vec4(local_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 1.25 + 0.18 - wear * 0.30
			+ up_dust * 0.25, 0.55, 0.97);
	AO = ao;
	AO_LIGHT_AFFECT = 0.45;
	SPECULAR = 0.32;
}
"##) }
pub fn PLASTIC_GLASS_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec3 emission_color : source_color = vec3(0.0);
uniform float emission_energy = 0.0;
uniform float kind = 0.0;  // 0 button/lamp plastic, 1 display glass
uniform float tile_m = 0.20;
uniform float seed_v = 0.0;
uniform float normal_strength = 0.55;
varying vec3 lpos;
varying vec3 lnormal;
void vertex() {
	lpos = VERTEX;
	lnormal = NORMAL;
}
void fragment() {
	vec3 an = abs(lnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec3 sp = lpos / tile_m + vec3(seed_v, seed_v * 1.7, seed_v * 0.6);
	vec2 uvx = sp.zy;
	vec2 uvy = sp.xz;
	vec2 uvz = sp.xy;
	vec3 tex = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough_tex = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	float lum = dot(tex, vec3(0.299, 0.587, 0.114));
	// fingerprint / palm smudge blotches at finger scale
	float smudge = texture(macro_tex, lpos.xz / 0.055
			+ lpos.yy / 0.09 + seed_v).r;
	float smudge2 = texture(macro_tex, lpos.xy / 0.035
			+ vec2(0.43, 0.17) + seed_v).r;
	float finger = smoothstep(0.52, 0.92, smudge * 0.65 + smudge2 * 0.45);
	vec3 alb;
	float rough;
	if (kind < 0.5) {
		// vivid moulded plastic: colour stays, photographed
		// scratches lighten toward pale worn plastic
		alb = tint * mix(0.88, 1.08, lum);
		float scratch = smoothstep(0.93, 0.99, lum);
		alb = mix(alb, mix(tint, vec3(0.92), 0.55), scratch * 0.38);
		// polished centre of the button top where thumbs land
		float rad = length(lpos.xz);
		float top = smoothstep(0.55, 0.95, lnormal.y);
		float polish = top * (1.0 - smoothstep(0.02, 0.10, rad));
		alb = mix(alb, alb * 1.08 + vec3(0.01), polish * 0.35);
		alb = mix(alb, alb * 1.06 + vec3(0.008), finger * 0.22);
		alb *= mix(0.78, 1.0, ao);
		rough = clamp(rough_tex * 0.55 + 0.10 - polish * 0.16
				- finger * 0.12, 0.16, 0.58);
		SPECULAR = 0.62;
	} else {
		// dark display glass: smears/scratches from the dirty
		// plastic maps lift the colour and roughness locally
		float smear = clamp((lum - 0.48) * 2.2, 0.0, 1.0);
		alb = tint * mix(0.70, 1.35, lum);
		alb = mix(alb, vec3(0.20, 0.24, 0.24),
				clamp(smear * 0.20 + finger * 0.10, 0.0, 0.30));
		alb *= mix(0.82, 1.0, ao);
		rough = clamp(0.07 + rough_tex * 0.22 + smear * 0.30
				+ finger * 0.18, 0.06, 0.62);
		SPECULAR = 0.45;
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(lnormal.x + 0.0001);
	float sy = sign(lnormal.y + 0.0001);
	float sz = sign(lnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 local_n = normalize(lnormal + (normalize(wn) - lnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * MODEL_MATRIX
			* vec4(local_n, 0.0)).xyz);
	ROUGHNESS = rough;
	AO = ao;
	AO_LIGHT_AFFECT = 0.35;
	EMISSION = emission_color * emission_energy
			* mix(0.80, 1.05, lum);
	if (kind > 0.5) {
		// sky sheen at grazing angles + one soft diagonal
		// reflection streak across the display face
		float fres = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 3.0);
		float streak = exp(-pow((lpos.x * 0.85 + lpos.z * 1.6
				+ 0.10) * 4.5, 2.0));
		EMISSION += vec3(0.45, 0.55, 0.62)
				* (fres * 0.09 + streak * 0.05)
				* (1.0 - finger * 0.55);
	}
}
"##) }
pub fn WOOD_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float tile_m = 1.0;
uniform vec2 uv_offset = vec2(0.0);
uniform float uv_mode = 0.0;
uniform float normal_strength = 0.85;
uniform float rough_mul = 1.1;
uniform float weather = 0.0;
// winter wood snow (batches 47-48): thin snow held in the plank
// joints with a frozen sheen where feet wear it through on the
// alighting deck / stair treads (snow_mode 0), and a drift cap on
// bench slats / fence top rails / handrails (snow_mode 1, no
// footprints, snow held in the grain cracks). snow_strength is 0
// for every other wood part and snow_amount 0 outside winter, so
// other seasons and parts are untouched. Same world-space drift /
// trample / glint field as the ground snow (batches 44-46);
// sun_dir / sparkle / shade follow the day cycle in
// _update_daylight. snow_top_lo/hi narrow the cap on round rails.
// Batch 61 adds snow_mode 2 for the winch-bicycle pedal tops:
// feet brush the boards thin on every revolution, so only a
// patchy frosting lodges in the grain cracks. The pedals stay
// level while travelling in a circle, so snow_local samples the
// pattern in model space and it rides with each pedal instead
// of swimming through the world-space field. Batch 62 adds
// snow_mode 3 for the winch drum barrel: the exposed wood strips
// beside the rope wraps hold a patchy cap glued in model space
// (snow_local 2 = cylinder -Z up before merging, 1 = drum-space
// Y up once merged), so it turns with the drum instead of
// swimming; signed top test, so the underside stays bare.
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.0;
uniform float snow_mode = 0.0;
uniform float snow_local = 0.0;
uniform vec2 snow_seed = vec2(0.0);
uniform float snow_top_lo = 0.35;
uniform float snow_top_hi = 0.80;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
varying vec3 lpos;
varying vec3 lnormal;
float w_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float w_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(w_hash12(i), w_hash12(i + vec2(1, 0)), f.x),
			mix(w_hash12(i + vec2(0, 1)), w_hash12(i + vec2(1, 1)), f.x), f.y);
}
float w_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * w_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float w_snow_height(vec2 p) {
	return w_fbm(p * 0.55) * 0.75 + w_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	lpos = VERTEX;
	lnormal = NORMAL;
}
void fragment() {
	vec2 uv = UV / tile_m + uv_offset;
	if (uv_mode > 0.5) {
		// cylinder UVs: u around, v along the axis -> grain along axis
		uv = vec2(UV.y * 3.0, UV.x * 0.55) + uv_offset;
	}
	vec3 alb = texture(albedo_tex, uv).rgb * tint;
	float macro = texture(macro_tex, wpos.xz / 6.0 + wpos.yy / 9.0).r;
	alb *= mix(0.86, 1.10, macro);
	if (weather > 0.001) {
		// sun-bleached old timber: grey the colour out, darken the
		// cracks (AO) and let dirt settle in the grain
		float lum = dot(alb, vec3(0.299, 0.587, 0.114));
		alb = mix(alb, vec3(lum) * vec3(1.02, 0.99, 0.94), weather * 0.55);
		float ao_w = texture(ao_tex, uv).r;
		alb *= mix(1.0, 0.72 + 0.28 * ao_w, weather);
		float grime = texture(macro_tex, wpos.xz / 1.7 + wpos.yy / 2.3).r;
		alb *= mix(1.0, mix(0.72, 1.05, grime), weather);
	}
	float dk_cover = 0.0;
	float dk_crust = 0.0;
	float dk_foot = 0.0;
	// wood box meshes render inside-out (winding), so the
	// visible tread top carries a downward vertex normal;
	// abs() picks out the horizontal boards either way
	float dk_top = snow_mode > 2.5
			? smoothstep(snow_top_lo, snow_top_hi,
					snow_local > 1.5 ? -lnormal.z : lnormal.y)
			: smoothstep(snow_top_lo, snow_top_hi,
					abs(snow_local > 0.5 ? lnormal.y : wnormal.y));
	vec3 dk_dn = vec3(0.0, 1.0, 0.0);
	vec2 dk_sp = wpos.xz;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// only up-facing boards hold snow; tread nosings and
		// deck edges stay bare frozen timber. Local pedal snow
		// is scaled up so the drift varies across a 20 cm board
		vec2 sp = snow_mode > 2.5
				? (snow_local > 1.5
						? vec2(lpos.x, lpos.y) * 2.6 + snow_seed
						: lpos.xz * 2.6 + snow_seed)
				: (snow_local > 0.5
						? lpos.xz * 2.6 + snow_seed : wpos.xz);
		dk_sp = sp;
		float dk_macro = snow_mode > 2.5
				? texture(macro_tex, sp * 0.37).r
				: (snow_local > 0.5
						? texture(macro_tex,
								lpos.xz / 0.35 + snow_seed * 0.37).r
						: macro);
		float drift = w_fbm(sp * 0.55);
		float grain = w_vnoise(sp * 22.0 + 4.7);
		float trample = w_fbm(vec2(sp.x * 0.38, sp.y * 1.35) + 7.7);
		float packed = smoothstep(0.56, 0.80, trample)
				* (1.0 - step(0.5, snow_mode));
		float row = floor(sp.y / 0.62);
		float fx = sp.x + mod(row, 2.0) * 0.17;
		vec2 fcell = vec2(floor(fx / 0.34), row);
		vec2 flocal = vec2(fract(fx / 0.34) - 0.5,
				fract(sp.y / 0.62) - 0.5);
		float fell = length(flocal * vec2(1.9, 1.0));
		dk_foot = (1.0 - smoothstep(0.16, 0.30, fell))
				* step(0.42, w_hash12(fcell * 1.37 + 3.1))
				* (0.25 + 0.75 * packed)
				* (1.0 - step(0.5, snow_mode));
		float e = 0.07;
		float h0 = w_snow_height(sp);
		float hx = w_snow_height(sp + vec2(e, 0.0));
		float hz = w_snow_height(sp + vec2(0.0, e));
		vec3 dk_dn_raw = normalize(vec3(
				-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		if (snow_mode > 2.5) {
			// drum-local snow normal rides around with the barrel
			vec3 dk_up = snow_local > 1.5
					? vec3(0.0, 0.0, -1.0) : vec3(0.0, 1.0, 0.0);
			vec3 dk_bit = snow_local > 1.5
					? vec3(0.0, 1.0, 0.0) : vec3(0.0, 0.0, 1.0);
			dk_dn = normalize((MODEL_MATRIX * vec4(
					vec3(1.0, 0.0, 0.0) * dk_dn_raw.x
					+ dk_up * dk_dn_raw.y
					+ dk_bit * dk_dn_raw.z, 0.0)).xyz);
		} else {
			dk_dn = dk_dn_raw;
		}
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 dk_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n);
		dk_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		dk_alb = mix(dk_alb, shade_tint * 0.50, hollow * 0.45);
		dk_alb = mix(dk_alb, vec3(0.32, 0.39, 0.52), packed * 0.50);
		dk_alb = mix(dk_alb, shade_tint * 0.44, dk_foot * 0.55);
		if (snow_mode > 2.5) {
			dk_alb *= 1.14;
		} else if (snow_mode > 1.5) {
			dk_alb *= 1.08;
		} else if (snow_mode > 0.5) {
			dk_alb *= 1.16;
		}
		dk_crust = smoothstep(0.58, 0.82, w_fbm(sp * 0.9 + 31.0));
		float joint;
		float board;
		if (snow_mode > 2.5) {
			// drum barrel: turning sheds most snow, leaving a
			// patchy cap plus snow lodged in the grain cracks
			joint = smoothstep(0.78, 0.38,
					texture(ao_tex, uv).r) * 0.55;
			board = 0.34 + smoothstep(0.30, 0.62,
					drift * 0.75 + dk_macro * 0.35) * 0.48;
		} else if (snow_mode > 1.5) {
			// pedal tops: shoes brush the board thin every
			// revolution, leaving patchy frost plus snow
			// lodged in the grain cracks (dark AO)
			joint = smoothstep(0.78, 0.38,
					texture(ao_tex, uv).r) * 0.55;
			board = 0.08 + smoothstep(0.30, 0.62,
					drift * 0.75 + dk_macro * 0.35) * 0.34;
		} else if (snow_mode > 0.5) {
			// bench slats / rails: nobody walks here, so no
			// trample lane or footprints; a thicker drift cap
			// with snow held in the grain cracks (dark AO)
			joint = smoothstep(0.78, 0.38,
					texture(ao_tex, uv).r) * 0.55;
			board = 0.42 + smoothstep(0.30, 0.62,
					drift * 0.75 + dk_macro * 0.35) * 0.53;
		} else {
			// plank joints: the deck texture lays 10 plank rows
			// per tile, so seams sit on fract(uv.y * 10) == 0;
			// dark AO (grain cracks, nail pits) holds snow too
			float seam = min(fract(uv.y * 10.0),
					1.0 - fract(uv.y * 10.0));
			joint = max(1.0 - smoothstep(0.0, 0.085, seam),
					smoothstep(0.75, 0.35,
						texture(ao_tex, uv).r) * 0.7);
			// thin drift cover on the boards, worn through on
			// the trampled walking lane; joints and footprint
			// hollows keep their snow where feet sweep boards
			board = smoothstep(0.36, 0.66,
					drift * 0.72 + dk_macro * 0.34) * 0.50;
			board *= 1.0 - packed * 0.55;
		}
		dk_cover = snow_amount * snow_strength * dk_top * clamp(
				board + joint * (0.55 + 0.45 * drift_n)
				+ dk_foot * 0.35, 0.0, 1.0);
		// uncovered boards read frozen-damp blue-grey timber,
		// not summer brown
		alb = mix(alb, alb * vec3(0.74, 0.78, 0.90),
				snow_amount * dk_top * (1.0 - dk_cover) * 0.50);
		alb = mix(alb, dk_alb, dk_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	NORMAL_MAP = texture(normal_tex, uv).rgb;
	NORMAL_MAP_DEPTH = normal_strength * (1.0 - dk_cover * 0.85);
	ROUGHNESS = clamp(texture(roughness_tex, uv).r * rough_mul, 0.5, 1.0);
	AO = texture(ao_tex, uv).r;
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = 0.3;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wears off the boards
		float damp = dk_top * (1.0 - dk_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.55);
		SPECULAR = mix(SPECULAR, 0.55, damp * 0.6);
	}
	if (dk_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * dk_dn),
				dk_cover * dk_top));
		ROUGHNESS = mix(ROUGHNESS,
				mix(0.68, 0.38, dk_crust) + dk_foot * 0.15,
				dk_cover);
		SPECULAR = mix(SPECULAR, 0.42, dk_cover);
		BACKLIGHT = shade_tint * 0.14 * dk_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(dk_sp * 55.0);
		float hc = w_hash12(cell);
		vec3 facet = normalize(dk_dn + vec3(
				w_hash12(cell + 17.0) - 0.5,
				w_hash12(cell + 29.0) - 0.5,
				w_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * dk_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn STONE_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float tile_m = 2.4;
uniform float normal_strength = 0.9;
uniform float moss_strength = 0.55;
uniform float rough_mul = 1.05;
// winter cap snow (batch 50): only the sign slabs and the stone
// lantern roof variant opt in via snow_strength; every other
// stone part (pyramid, statues, pillars, walls) keeps 0 and is
// untouched. Same world-space drift / glint field as the ground
// snow (batches 44-49); sun_dir / sparkle / shade follow the
// day cycle in _update_daylight, snow_amount the season.
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.0;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
float st_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float st_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(st_hash12(i), st_hash12(i + vec2(1, 0)), f.x),
			mix(st_hash12(i + vec2(0, 1)), st_hash12(i + vec2(1, 1)), f.x), f.y);
}
float st_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * st_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float st_snow_height(vec2 p) {
	return st_fbm(p * 0.55) * 0.75 + st_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / tile_m;
	vec2 uvy = wpos.xz / tile_m;
	vec2 uvz = wpos.xy / tile_m;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	alb *= tint;
	float macro = texture(macro_tex, wpos.xz / 11.0 + wpos.yy / 17.0).r;
	float macro2 = texture(macro_tex, wpos.zy / 4.3 + vec2(0.31, 0.57)).r;
	alb *= mix(0.84, 1.10, macro) * mix(0.92, 1.05, macro2);
	// moss on up-facing stone and in the joints / crevices
	float moss_n = texture(macro_tex, wpos.xz / 2.6 + wpos.yy / 3.9).r;
	float moss = smoothstep(0.15, 0.70, wnormal.y)
			* smoothstep(0.30, 0.65, moss_n);
	moss += (1.0 - ao) * 0.35 * smoothstep(0.45, 0.75, macro2);
	moss = clamp(moss, 0.0, 1.0) * moss_strength;
	float lum = dot(alb, vec3(0.299, 0.587, 0.114));
	vec3 moss_col = vec3(0.14, 0.27, 0.09) * (0.55 + lum * 1.5);
	alb = mix(alb, moss_col, moss);
	// dirt splash near the ground line
	alb *= mix(0.72, 1.0, smoothstep(0.0, 0.85, wpos.y));
	float st_cover = 0.0;
	float st_crust = 0.0;
	float st_top = smoothstep(0.45, 0.85, wnormal.y);
	vec3 st_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// untouched caps hold a thick drift; the mortar joints
		// and AO crevices keep their snow where the cap thins,
		// and the bare top reads frozen-damp. Only up-facing
		// stone is covered, so the carved sign faces (and their
		// gilt lettering) stay exactly as readable as in summer
		vec2 sp = wpos.xz;
		float drift = st_fbm(sp * 0.55);
		float grain = st_vnoise(sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = st_snow_height(sp);
		float hx = st_snow_height(sp + vec2(e, 0.0));
		float hz = st_snow_height(sp + vec2(0.0, e));
		st_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 st_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n) * 1.16;
		st_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		st_alb = mix(st_alb, shade_tint * 0.58, hollow * 0.45);
		st_crust = smoothstep(0.58, 0.82, st_fbm(sp * 0.9 + 31.0));
		float joint_snow = smoothstep(0.78, 0.38, ao) * 0.60;
		float board = 0.72 + smoothstep(0.28, 0.60,
				drift * 0.75 + macro * 0.35) * 0.26;
		st_cover = snow_amount * snow_strength * st_top * clamp(
				board + joint_snow * (0.55 + 0.45 * drift_n),
				0.0, 1.0);
		alb = mix(alb, alb * vec3(0.74, 0.78, 0.90),
				snow_amount * st_top * (1.0 - st_cover) * 0.50);
		alb = mix(alb, st_alb, st_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * rough_mul, 0.55, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.55;
	SPECULAR = 0.28;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wears off the cap top
		float damp = st_top * (1.0 - st_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.55);
		SPECULAR = mix(SPECULAR, 0.55, damp * 0.6);
	}
	if (st_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * st_dn),
				st_cover * st_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, st_crust),
				st_cover);
		SPECULAR = mix(SPECULAR, 0.42, st_cover);
		BACKLIGHT = shade_tint * 0.14 * st_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = st_hash12(cell);
		vec3 facet = normalize(st_dn + vec3(
				st_hash12(cell + 17.0) - 0.5,
				st_hash12(cell + 29.0) - 0.5,
				st_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * st_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn MOSS_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec3 season_color : source_color = vec3(1.0);
uniform float season_mix = 0.0;
uniform float tile_m = 0.85;
uniform float normal_strength = 0.9;
varying vec3 wpos;
varying vec3 wnormal;
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / tile_m;
	vec2 uvy = wpos.xz / tile_m;
	vec2 uvz = wpos.xy / tile_m;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	alb *= tint;
	float macro = texture(macro_tex, wpos.xz / 3.1 + wpos.yy / 4.7).r;
	float macro2 = texture(macro_tex, wpos.zy / 1.3 + vec2(0.43, 0.19)).r;
	alb *= mix(0.72, 1.12, macro) * mix(0.86, 1.06, macro2);
	// damp shadowed underside: moss darkens where it faces down
	alb *= mix(0.55, 1.0, smoothstep(-0.6, 0.45, wnormal.y));
	float lum = dot(alb, vec3(0.299, 0.587, 0.114));
	alb = mix(alb, season_color * (0.30 + lum * 1.55), season_mix);
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough, 0.7, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.6;
	SPECULAR = 0.22;
	BACKLIGHT = alb * 0.18;
}
"##) }
pub fn ROCK_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D moss_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec3 moss_tint : source_color = vec3(0.92, 1.0, 0.86);
uniform float tile_m = 1.5;
uniform float normal_strength = 0.9;
uniform float snow_mix = 0.0;
varying vec3 wpos;
varying vec3 wnormal;
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / tile_m;
	vec2 uvy = wpos.xz / tile_m;
	vec2 uvz = wpos.xy / tile_m;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	alb *= tint;
	// pull the photo's yellow strata streaks toward neutral grey
	float lum0 = dot(alb, vec3(0.299, 0.587, 0.114));
	alb = mix(alb, vec3(lum0), 0.20);
	float macro = texture(macro_tex, wpos.xz / 7.0 + wpos.yy / 11.0).r;
	float macro2 = texture(macro_tex, wpos.zy / 2.9 + vec2(0.57, 0.23)).r;
	alb *= mix(0.78, 1.08, macro) * mix(0.88, 1.04, macro2);
	// pale lichen speckle on the drier, non-mossy faces
	float lichen = smoothstep(0.68, 0.88, macro2)
			* smoothstep(-0.2, 0.35, wnormal.y) * 0.22;
	alb = mix(alb, vec3(0.72, 0.76, 0.64), lichen);
	// moss mats: patchy on top, creeping into damp crevices
	float moss_n = texture(macro_tex, wpos.xz / 1.7 + wpos.yy / 2.6).r;
	float moss = smoothstep(0.12, 0.62, wnormal.y)
			* smoothstep(0.22, 0.55, moss_n);
	moss += (1.0 - ao) * 0.5 * smoothstep(0.36, 0.66, macro)
			* smoothstep(-0.35, 0.25, wnormal.y);
	moss = clamp(moss, 0.0, 1.0) * 0.95;
	// damp halo where the mat thins out
	alb *= 1.0 - 0.28 * smoothstep(0.05, 0.45, moss)
			* (1.0 - smoothstep(0.45, 0.85, moss));
	vec2 mvx = wpos.zy / 0.85;
	vec2 mvy = wpos.xz / 0.85;
	vec2 mvz = wpos.xy / 0.85;
	vec3 moss_col = (texture(moss_tex, mvx).rgb * blend.x
			+ texture(moss_tex, mvy).rgb * blend.y
			+ texture(moss_tex, mvz).rgb * blend.z) * moss_tint;
	moss_col *= mix(0.75, 1.10, macro2);
	alb = mix(alb, moss_col, moss);
	// soil dirt climbing the base
	float dirt = 1.0 - smoothstep(0.0, 0.55, wpos.y);
	alb = mix(alb, alb * vec3(0.62, 0.54, 0.42), dirt * 0.55);
	// winter snow resting on the top, moss and all
	float lum = dot(alb, vec3(0.299, 0.587, 0.114));
	float snow = smoothstep(0.38, 0.82, wnormal.y) * snow_mix;
	alb = mix(alb, vec3(0.88, 0.91, 0.94) * (0.45 + lum * 1.15), snow);
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	// the moss cushion softens the rock relief where it grows
	float nstr = normal_strength * (1.0 - moss * 0.55);
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal) * nstr);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 1.08 + moss * 0.1, 0.6, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.55;
	SPECULAR = 0.26;
}
"##) }
pub fn ROOF_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float tile_m = 2.2;
uniform float normal_strength = 0.9;
uniform float course_axis = 0.0;
// winter roof snow (batch 52): the same world-space drift /
// glint field as the ground snow (batches 44-51) laid over the
// thatch slopes. snow_amount follows the season, sun_dir /
// sparkle / shade the day cycle in _update_daylight. The flat
// station roof holds a thick blanket; the shop gable keeps
// less, thickest at the ridge (snow_low_y..snow_high_y) and
// lodged behind each thatch course, with slide streaks worn
// down the slope. Other seasons are untouched.
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.0;
uniform float snow_low_y = 3.0;
uniform float snow_high_y = 4.75;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
float rf_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float rf_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(rf_hash12(i), rf_hash12(i + vec2(1, 0)), f.x),
			mix(rf_hash12(i + vec2(0, 1)), rf_hash12(i + vec2(1, 1)), f.x), f.y);
}
float rf_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * rf_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float rf_snow_height(vec2 p) {
	return rf_fbm(p * 0.55) * 0.75 + rf_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / tile_m;
	vec2 uvy = wpos.xz / tile_m;
	vec2 uvz = wpos.xy / tile_m;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	alb *= tint;
	float macro = texture(macro_tex, wpos.xz / 9.0 + wpos.yy / 13.0).r;
	float macro2 = texture(macro_tex, wpos.zy / 3.7 + vec2(0.53, 0.21)).r;
	alb *= mix(0.88, 1.14, macro) * mix(0.92, 1.06, macro2);
	// thatch courses: a soft shadow line every 0.55 m down the slope
	float slope_pos = mix(wpos.z, wpos.x, course_axis);
	float course = fract(slope_pos / 0.75);
	float course_shadow = mix(0.86, 1.0, smoothstep(0.0, 0.14, course))
			* (0.94 + 0.06 * smoothstep(0.14, 1.0, course));
	alb *= mix(1.0, course_shadow, smoothstep(0.25, 0.75, wnormal.y));
	// moss creeping over the weather side of the thatch
	float moss_n = texture(macro_tex, wpos.xz / 3.4 + wpos.yy / 5.1).r;
	float moss = smoothstep(0.25, 0.80, wnormal.y)
			* smoothstep(0.55, 0.85, moss_n) * 0.35;
	float lum = dot(alb, vec3(0.299, 0.587, 0.114));
	alb = mix(alb, vec3(0.16, 0.28, 0.10) * (0.5 + lum * 1.6), moss);
	// shadowed underside of the thatch slab
	alb *= mix(0.42, 1.0, smoothstep(-0.7, 0.25, wnormal.y));
	float rf_cover = 0.0;
	float rf_crust = 0.0;
	float rf_top = smoothstep(0.35, 0.75, wnormal.y);
	vec3 rf_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		vec2 sp = wpos.xz;
		float drift = rf_fbm(sp * 0.55);
		float grain = rf_vnoise(sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = rf_snow_height(sp);
		float hx = rf_snow_height(sp + vec2(e, 0.0));
		float hz = rf_snow_height(sp + vec2(0.0, e));
		rf_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 rf_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n) * 1.08;
		rf_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		rf_alb = mix(rf_alb, shade_tint * 0.58, hollow * 0.55);
		rf_crust = smoothstep(0.58, 0.82, rf_fbm(sp * 0.9 + 31.0));
		// slope hold: the near-flat station roof keeps almost
		// everything, the 24-degree shop gable sheds some
		float hold = mix(0.52, 1.0, smoothstep(0.80, 0.99, wnormal.y));
		// ridge drift: thickest up high, thinning to the eaves
		float ridge = mix(0.45, 1.0, smoothstep(snow_low_y,
				snow_high_y, wpos.y));
		// snow lodged behind each thatch course line and in
		// the AO crevices stays where the blanket thins
		float course_snow = (1.0 - smoothstep(0.0, 0.20, course)) * 0.35;
		float joint_snow = smoothstep(0.78, 0.38, ao) * 0.45;
		// slide streaks: channels worn down the slope where
		// snow has slipped off the steep part
		float across = mix(wpos.x, wpos.z, course_axis);
		float streak = rf_vnoise(vec2(across * 2.2, slope_pos * 0.35));
		float slide = smoothstep(0.62, 0.85, streak)
				* (1.0 - hold) * 0.55;
		float board = 0.40 + smoothstep(0.28, 0.60,
				drift * 0.75 + macro * 0.35) * 0.42;
		rf_cover = snow_amount * snow_strength * rf_top * clamp(
				board * hold * ridge
				+ (course_snow + joint_snow) * (0.45 + 0.55 * drift_n)
				- slide, 0.0, 1.0);
		// bare thatch where the snow wore off reads frozen-damp
		alb = mix(alb, alb * vec3(0.72, 0.76, 0.88),
				snow_amount * rf_top * (1.0 - rf_cover) * 0.55);
		alb = mix(alb, rf_alb, rf_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 1.15, 0.75, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.55;
	SPECULAR = 0.22;
	BACKLIGHT = alb * 0.12;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wore off the slope
		float damp = rf_top * (1.0 - rf_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.55);
		SPECULAR = mix(SPECULAR, 0.55, damp * 0.6);
	}
	if (rf_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * rf_dn),
				rf_cover * rf_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, rf_crust),
				rf_cover);
		SPECULAR = mix(SPECULAR, 0.42, rf_cover);
		BACKLIGHT = shade_tint * 0.14 * rf_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = rf_hash12(cell);
		vec3 facet = normalize(rf_dn + vec3(
				rf_hash12(cell + 17.0) - 0.5,
				rf_hash12(cell + 29.0) - 0.5,
				rf_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * rf_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn CANVAS_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float tile_m = 1.0;
uniform float normal_strength = 0.85;
uniform float snow_amount = 0.0;
uniform float snow_strength = 1.0;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
float cv_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float cv_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(cv_hash12(i), cv_hash12(i + vec2(1, 0)), f.x),
			mix(cv_hash12(i + vec2(0, 1)), cv_hash12(i + vec2(1, 1)), f.x), f.y);
}
float cv_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * cv_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float cv_snow_height(vec2 p) {
	return cv_fbm(p * 0.55) * 0.75 + cv_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / tile_m;
	vec2 uvy = wpos.xz / tile_m;
	vec2 uvz = wpos.xy / tile_m;
	// mip bias softens the fine weave so it does not moire at
	// grazing angles on the long canopy
	vec3 alb = texture(albedo_tex, uvx, 0.9).rgb * blend.x
			+ texture(albedo_tex, uvy, 0.9).rgb * blend.y
			+ texture(albedo_tex, uvz, 0.9).rgb * blend.z;
	float ao = texture(ao_tex, uvx, 0.9).r * blend.x
			+ texture(ao_tex, uvy, 0.9).r * blend.y
			+ texture(ao_tex, uvz, 0.9).r * blend.z;
	float rough = texture(roughness_tex, uvx, 0.9).r * blend.x
			+ texture(roughness_tex, uvy, 0.9).r * blend.y
			+ texture(roughness_tex, uvz, 0.9).r * blend.z;
	alb *= tint;
	// large weather stains + fine grime mottle
	float macro = texture(macro_tex, wpos.xz / 7.0 + wpos.yy / 11.0).r;
	float macro2 = texture(macro_tex, wpos.xz / 2.3 + vec2(0.37, 0.71)).r;
	alb *= mix(0.74, 1.08, macro) * mix(0.88, 1.05, macro2);
	float stain = smoothstep(0.62, 0.92,
			texture(macro_tex, wpos.xz / 4.1 + vec2(0.83, 0.19)).r);
	alb = mix(alb, alb * vec3(0.66, 0.62, 0.52), stain * 0.7);
	// sewn panels: seam shadow + dashed stitching every 1.575 m in X,
	// only on the broad top/bottom faces
	float face = smoothstep(0.45, 0.85, abs(wnormal.y));
	float seam_d = abs(fract(wpos.x / 1.575) - 0.5) * 1.575;
	float seam = (1.0 - smoothstep(0.012, 0.045, seam_d)) * face;
	alb *= 1.0 - seam * 0.38;
	float stitch_d = abs(abs(fract(wpos.x / 1.575) - 0.5) * 1.575 - 0.055);
	float stitch = (1.0 - smoothstep(0.006, 0.020, stitch_d))
			* step(0.45, fract(wpos.z / 0.09)) * face;
	alb = mix(alb, alb * 1.35 + vec3(0.05), stitch * 0.5);
	// canvas sag between the timber posts: soft dip mid-span
	float span = fract((wpos.x + 12.35) / 6.175);
	float sag = sin(span * 3.14159);
	alb *= mix(1.0, 0.90 + 0.10 * sag, face);
	// wrinkle streaks running down the slope (stretched noise)
	float wrinkle = texture(macro_tex,
			vec2(wpos.x / 0.55, wpos.z / 3.0)).r;
	alb *= mix(1.0, mix(0.94, 1.04, wrinkle), face);
	// shadowed underside, warm translucency against low sun
	alb *= mix(0.90, 1.0, smoothstep(-0.7, 0.25, wnormal.y));
	// winter snow blanket on the flat canopy (batch 54)
	float cv_cover = 0.0;
	float cv_crust = 0.0;
	float cv_top = smoothstep(0.35, 0.75, wnormal.y);
	vec3 cv_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		vec2 sp = wpos.xz;
		float drift = cv_fbm(sp * 0.55);
		float grain = cv_vnoise(sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = cv_snow_height(sp);
		float hx = cv_snow_height(sp + vec2(e, 0.0));
		float hz = cv_snow_height(sp + vec2(0.0, e));
		cv_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 cv_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n) * 1.08;
		cv_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		cv_alb = mix(cv_alb, shade_tint * 0.58, hollow * 0.55);
		cv_crust = smoothstep(0.58, 0.82, cv_fbm(sp * 0.9 + 31.0));
		// near-flat tent: thick blanket, deepest mid-span
		// where the canvas sags between the posts, lodged
		// along the sewn seams and in the weave AO; the
		// wrinkle streaks melt thin first
		float seam_snow = seam * 0.35
				+ smoothstep(0.78, 0.38, ao) * 0.30;
		float melt = smoothstep(0.62, 0.85, wrinkle) * 0.26
				* (1.0 - sag * 0.55);
		float board = 0.44 + smoothstep(0.28, 0.60,
				drift * 0.80 + macro * 0.30) * 0.42;
		cv_cover = snow_amount * snow_strength * cv_top * clamp(
				board * (0.62 + 0.48 * sag)
				+ seam_snow * (0.45 + 0.55 * drift_n)
				- melt, 0.0, 1.0);
		// bare canvas where the snow wore off reads frozen-damp
		alb = mix(alb, alb * vec3(0.72, 0.76, 0.88),
				snow_amount * cv_top * (1.0 - cv_cover) * 0.50);
		alb = mix(alb, cv_alb, cv_cover * 0.88);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 1.1, 0.8, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = 0.18;
	BACKLIGHT = alb * 0.55;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wore off the canvas;
		// the blanket also dims the warm translucency, seen
		// from underneath as well as on top
		float damp = cv_top * (1.0 - cv_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.50);
		SPECULAR = mix(SPECULAR, 0.50, damp * 0.55);
		BACKLIGHT *= 1.0 - snow_amount * face * 0.45
				- cv_cover * 0.35;
	}
	if (cv_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * cv_dn),
				cv_cover * cv_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, cv_crust),
				cv_cover);
		SPECULAR = mix(SPECULAR, 0.42, cv_cover);
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = cv_hash12(cell);
		vec3 facet = normalize(cv_dn + vec3(
				cv_hash12(cell + 17.0) - 0.5,
				cv_hash12(cell + 29.0) - 0.5,
				cv_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * cv_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn AWNING_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float tile_m = 0.6;
uniform float seam_axis = 0.0;
uniform float seam_period = 1.05;
uniform float seam_offset = 0.0;
uniform float seed_v = 0.0;
uniform float normal_strength = 0.85;
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.90;
uniform float snow_low_y = 2.35;
uniform float snow_high_y = 3.05;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
float aw_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float aw_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(aw_hash12(i), aw_hash12(i + vec2(1, 0)), f.x),
			mix(aw_hash12(i + vec2(0, 1)), aw_hash12(i + vec2(1, 1)), f.x), f.y);
}
float aw_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * aw_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float aw_snow_height(vec2 p) {
	return aw_fbm(p * 0.55) * 0.75 + aw_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / tile_m + seed_v;
	vec2 uvy = wpos.xz / tile_m + seed_v;
	vec2 uvz = wpos.xy / tile_m + seed_v;
	vec3 alb = texture(albedo_tex, uvx, 0.7).rgb * blend.x
			+ texture(albedo_tex, uvy, 0.7).rgb * blend.y
			+ texture(albedo_tex, uvz, 0.7).rgb * blend.z;
	float ao = texture(ao_tex, uvx, 0.7).r * blend.x
			+ texture(ao_tex, uvy, 0.7).r * blend.y
			+ texture(ao_tex, uvz, 0.7).r * blend.z;
	float rough = texture(roughness_tex, uvx, 0.7).r * blend.x
			+ texture(roughness_tex, uvy, 0.7).r * blend.y
			+ texture(roughness_tex, uvz, 0.7).r * blend.z;
	alb *= tint;
	// sun-fade patches + weather stains + fine grime
	float macro = texture(macro_tex, wpos.xz / 3.4 + seed_v).r;
	float macro2 = texture(macro_tex, wpos.xz / 1.4 + vec2(0.37, 0.71)).r;
	alb *= mix(0.80, 1.10, macro) * mix(0.90, 1.05, macro2);
	float fade = smoothstep(0.55, 0.95, macro);
	alb = mix(alb, alb * 0.72 + vec3(0.16, 0.14, 0.12), fade * 0.45);
	float stain = smoothstep(0.66, 0.94,
			texture(macro_tex, wpos.xz / 2.2 + vec2(0.83, 0.19)).r);
	alb = mix(alb, alb * vec3(0.68, 0.64, 0.54), stain * 0.65);
	// sewn seams at the stripe edges: shadow line + dashed stitch
	float face = smoothstep(0.45, 0.85, abs(wnormal.y));
	float scoord = mix(wpos.x, wpos.z, seam_axis);
	float ocoord = mix(wpos.z, wpos.x, seam_axis);
	float seam_d = abs(fract((scoord - seam_offset) / seam_period) - 0.5)
			* seam_period;
	float seam = (1.0 - smoothstep(0.008, 0.035, seam_d)) * face;
	alb *= 1.0 - seam * 0.42;
	float stitch_d = abs(abs(fract((scoord - seam_offset) / seam_period)
			- 0.5) * seam_period - 0.045);
	float stitch = (1.0 - smoothstep(0.005, 0.016, stitch_d))
			* step(0.45, fract(ocoord / 0.07)) * face;
	alb = mix(alb, alb * 1.4 + vec3(0.06), stitch * 0.55);
	// wrinkle streaks running down the slope
	float wrinkle = texture(macro_tex,
			vec2(scoord / 0.42, ocoord / 2.6) + seed_v).r;
	alb *= mix(1.0, mix(0.92, 1.05, wrinkle), face);
	// shadowed underside, warm translucency against low sun
	alb *= mix(0.88, 1.0, smoothstep(-0.7, 0.25, wnormal.y));
	// winter snow blanket on the canvas slope (batch 53)
	float aw_cover = 0.0;
	float aw_crust = 0.0;
	float aw_top = smoothstep(0.35, 0.75, wnormal.y);
	vec3 aw_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		vec2 sp = wpos.xz;
		float drift = aw_fbm(sp * 0.55);
		float grain = aw_vnoise(sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = aw_snow_height(sp);
		float hx = aw_snow_height(sp + vec2(e, 0.0));
		float hz = aw_snow_height(sp + vec2(0.0, e));
		aw_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 aw_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n) * 1.08;
		aw_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		aw_alb = mix(aw_alb, shade_tint * 0.58, hollow * 0.55);
		aw_crust = smoothstep(0.58, 0.82, aw_fbm(sp * 0.9 + 31.0));
		// flexible canvas sheds: thin blanket, stripes show
		// through; thickest at the top edge, lodged along
		// the sewn seams and in the weave AO
		float hold = mix(0.70, 1.0, smoothstep(0.80, 0.99, wnormal.y));
		float ridge = mix(0.55, 1.0, smoothstep(snow_low_y,
				snow_high_y, wpos.y));
		float seam_snow = seam * 0.35
				+ smoothstep(0.78, 0.38, ao) * 0.30;
		float slide = smoothstep(0.62, 0.85, wrinkle)
				* (1.0 - hold) * 0.50;
		float board = 0.50 + smoothstep(0.30, 0.58,
				drift * 0.80 + macro * 0.30) * 0.42;
		aw_cover = snow_amount * snow_strength * aw_top * clamp(
				board * hold * ridge
				+ seam_snow * (0.45 + 0.55 * drift_n)
				- slide, 0.0, 1.0);
		// bare canvas where the snow wore off reads frozen-damp
		alb = mix(alb, alb * vec3(0.72, 0.76, 0.88),
				snow_amount * aw_top * (1.0 - aw_cover) * 0.50);
		alb = mix(alb, aw_alb, aw_cover * 0.92);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 1.1, 0.8, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = 0.18;
	BACKLIGHT = alb * 0.5;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wore off the canvas;
		// the blanket also dims the warm translucency
		float damp = aw_top * (1.0 - aw_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.50);
		SPECULAR = mix(SPECULAR, 0.50, damp * 0.55);
		BACKLIGHT *= 1.0 - aw_cover * 0.65;
	}
	if (aw_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * aw_dn),
				aw_cover * aw_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, aw_crust),
				aw_cover);
		SPECULAR = mix(SPECULAR, 0.42, aw_cover);
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = aw_hash12(cell);
		vec3 facet = normalize(aw_dn + vec3(
				aw_hash12(cell + 17.0) - 0.5,
				aw_hash12(cell + 29.0) - 0.5,
				aw_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * aw_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn FLAG_CLOTH_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D colormap_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform vec3 tint : source_color = vec3(1.0);
uniform float tile_m = 0.45;
uniform float seed_v = 0.0;
uniform float hem_amount = 1.0;
uniform float use_colormap = 0.0;
uniform float normal_strength = 0.85;
varying vec3 wpos;
varying vec3 wnormal;
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / tile_m + seed_v;
	vec2 uvy = wpos.xz / tile_m + seed_v;
	vec2 uvz = wpos.xy / tile_m + seed_v;
	vec3 weave = texture(albedo_tex, uvx, 0.5).rgb * blend.x
			+ texture(albedo_tex, uvy, 0.5).rgb * blend.y
			+ texture(albedo_tex, uvz, 0.5).rgb * blend.z;
	float ao = texture(ao_tex, uvx, 0.5).r * blend.x
			+ texture(ao_tex, uvy, 0.5).r * blend.y
			+ texture(ao_tex, uvz, 0.5).r * blend.z;
	float rough = texture(roughness_tex, uvx, 0.5).r * blend.x
			+ texture(roughness_tex, uvy, 0.5).r * blend.y
			+ texture(roughness_tex, uvz, 0.5).r * blend.z;
	// dyed cloth: tint through the weave luminance so the coarse
	// threads read; banner mode keeps its printed colormap design
	float lum = dot(weave, vec3(0.333));
	vec3 alb = tint * mix(0.72, 1.18, lum);
	if (use_colormap > 0.5) {
		vec3 cmap = texture(colormap_tex, UV).rgb;
		alb = cmap * mix(0.80, 1.12, lum);
	}
	alb *= mix(0.88, 1.0, ao);
	// sun-fade patches: dye washes toward pale where the macro
	// noise is high; weather stains darken toward brown-grey
	float macro = texture(macro_tex, wpos.xy / 1.6 + wpos.zz / 2.1
			+ seed_v).r;
	float macro2 = texture(macro_tex, wpos.zy / 0.7
			+ vec2(0.37, 0.71) + seed_v).r;
	alb *= mix(0.86, 1.06, macro) * mix(0.93, 1.04, macro2);
	float fade = smoothstep(0.55, 0.95, macro);
	float grey = dot(alb, vec3(0.333));
	alb = mix(alb, vec3(grey) * 1.12 + vec3(0.05, 0.045, 0.035),
			fade * 0.42);
	float stain = smoothstep(0.68, 0.95,
			texture(macro_tex, wpos.xz / 1.1 + vec2(0.83, 0.19)
			+ seed_v).r);
	alb = mix(alb, alb * vec3(0.70, 0.66, 0.56), stain * 0.6);
	// stitched hem near the face-UV edges (box cloth / carpet):
	// shadow line + dashed stitching just inside the border
	vec2 edge = min(UV, 1.0 - UV);
	float edge_d = min(edge.x, edge.y);
	float hem = (1.0 - smoothstep(0.015, 0.05, edge_d)) * hem_amount;
	alb *= 1.0 - hem * 0.30;
	float stitch_d = abs(edge_d - 0.075);
	float dash = step(0.45, fract((UV.x + UV.y) * 26.0));
	float stitch = (1.0 - smoothstep(0.008, 0.025, stitch_d))
			* dash * hem_amount;
	alb = mix(alb, alb * 1.35 + vec3(0.06), stitch * 0.55);
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 1.1, 0.82, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = 0.15;
	// thin cloth: low sun glows through the weave
	BACKLIGHT = alb * 0.75;
}
"##) }
pub fn PERSON_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float mode = 0.0;  // 0 cloth, 1 skin, 2 hair
uniform float tile_m = 0.30;
uniform float seed_v = 0.0;
uniform float quilt = 0.0;
uniform float normal_strength = 0.7;
varying vec3 lpos;
varying vec3 lnormal;
void vertex() {
	lpos = VERTEX + vec3(seed_v * 7.31, seed_v * 3.17, seed_v * 5.53);
	lnormal = NORMAL;
}
void fragment() {
	vec3 an = abs(lnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = lpos.zy / tile_m;
	vec2 uvy = lpos.xz / tile_m;
	vec2 uvz = lpos.xy / tile_m;
	vec3 weave = texture(albedo_tex, uvx, 0.5).rgb * blend.x
			+ texture(albedo_tex, uvy, 0.5).rgb * blend.y
			+ texture(albedo_tex, uvz, 0.5).rgb * blend.z;
	float ao = texture(ao_tex, uvx, 0.5).r * blend.x
			+ texture(ao_tex, uvy, 0.5).r * blend.y
			+ texture(ao_tex, uvz, 0.5).r * blend.z;
	float rough_map = texture(roughness_tex, uvx, 0.5).r * blend.x
			+ texture(roughness_tex, uvy, 0.5).r * blend.y
			+ texture(roughness_tex, uvz, 0.5).r * blend.z;
	float macro = texture(macro_tex, lpos.xy / 0.55
			+ vec2(0.19, 0.63)).r;
	float macro2 = texture(macro_tex, lpos.zy / 0.23
			+ vec2(0.71, 0.29)).r;
	vec3 alb;
	float rough;
	float spec;
	vec3 back;
	if (mode < 0.5) {
		// dyed cloth: tint through the weave luminance, gentle
		// fade / grime mottle, optional quilted stitch rows
		float lum = dot(weave, vec3(0.333));
		alb = tint * mix(0.66, 1.22, lum);
		alb *= mix(0.90, 1.05, macro) * mix(0.94, 1.03, macro2);
		float fade = smoothstep(0.60, 0.95, macro);
		float grey = dot(alb, vec3(0.333));
		alb = mix(alb, vec3(grey) * 1.10 + vec3(0.04),
				fade * 0.28);
		alb *= mix(0.78, 1.0, ao);
		if (quilt > 0.5) {
			float row = abs(fract(lpos.y / 0.24) - 0.5) * 0.24;
			float seam = 1.0 - smoothstep(0.004, 0.018, row);
			alb *= 1.0 - seam * 0.38;
			float puff = sin(fract(lpos.y / 0.24) * 3.14159);
			alb *= mix(0.92, 1.05, puff);
			float stitch_d = abs(row - 0.030);
			float dash = step(0.40, fract(lpos.x / 0.045));
			float stitch = (1.0 - smoothstep(0.003, 0.010,
					stitch_d)) * dash;
			alb = mix(alb, alb * 1.4 + vec3(0.05), stitch * 0.5);
		}
		rough = clamp(rough_map * 1.08, 0.84, 1.0);
		spec = 0.16;
		back = alb * 0.30;
	} else if (mode < 1.5) {
		// skin: pore-scale mottle + rosy patches, oily sheen
		// variation, warm backlight as subsurface fake
		float pore = texture(macro_tex, lpos.xy / 0.045).r
				* blend.z
				+ texture(macro_tex, lpos.zy / 0.045).r
				* blend.x
				+ texture(macro_tex, lpos.xz / 0.045).r
				* blend.y;
		alb = tint * mix(0.94, 1.05, pore);
		alb *= mix(0.96, 1.03, macro);
		alb = mix(alb, alb * vec3(1.06, 0.90, 0.88),
				smoothstep(0.55, 0.9, macro2) * 0.55);
		rough = clamp(0.56 + (pore - 0.5) * 0.16
				+ (macro - 0.5) * 0.08, 0.42, 0.68);
		spec = 0.38;
		back = tint * vec3(0.42, 0.26, 0.20);
	} else {
		// hair: strand lines along the mesh UV flow with a
		// sheen band; tone varies per lock via macro noise
		float strand = fract(UV.x * 72.0 + macro * 2.4
				+ UV.y * 1.5);
		float profile = smoothstep(0.0, 0.45, strand)
				* (1.0 - smoothstep(0.55, 1.0, strand));
		alb = tint * mix(0.62, 1.28, profile);
		alb *= mix(0.82, 1.12, macro2);
		rough = clamp(0.62 - profile * 0.30, 0.32, 0.68);
		spec = 0.55;
		back = tint * 0.22;
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(lnormal.x + 0.0001);
	float sy = sign(lnormal.y + 0.0001);
	float sz = sign(lnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 local_n = normalize(lnormal + (normalize(wn) - lnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * MODEL_MATRIX
			* vec4(local_n, 0.0)).xyz);
	ROUGHNESS = rough;
	AO = ao;
	AO_LIGHT_AFFECT = 0.4;
	SPECULAR = spec;
	BACKLIGHT = back;
}
"##) }
pub fn HAND_ITEM_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float mode = 0.0;
uniform float tile_m = 0.2;
uniform float seed_v = 0.0;
uniform float wet = 0.0;
uniform float print_amount = 1.0;
uniform float normal_strength = 0.7;
varying vec3 lpos;
varying vec3 lnormal;
void vertex() {
	lpos = VERTEX + vec3(seed_v * 3.71, seed_v * 1.93, seed_v * 2.87);
	lnormal = NORMAL;
}
void fragment() {
	vec3 an = abs(lnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = lpos.zy / tile_m;
	vec2 uvy = lpos.xz / tile_m;
	vec2 uvz = lpos.xy / tile_m;
	vec3 tex = texture(albedo_tex, uvx, 0.5).rgb * blend.x
			+ texture(albedo_tex, uvy, 0.5).rgb * blend.y
			+ texture(albedo_tex, uvz, 0.5).rgb * blend.z;
	float ao = texture(ao_tex, uvx, 0.5).r * blend.x
			+ texture(ao_tex, uvy, 0.5).r * blend.y
			+ texture(ao_tex, uvz, 0.5).r * blend.z;
	float rough_map = texture(roughness_tex, uvx, 0.5).r * blend.x
			+ texture(roughness_tex, uvy, 0.5).r * blend.y
			+ texture(roughness_tex, uvz, 0.5).r * blend.z;
	float lum = dot(tex, vec3(0.333));
	float macro = texture(macro_tex, lpos.xy / 0.42
			+ lpos.zz / 0.31 + seed_v).r;
	float macro2 = texture(macro_tex, lpos.zy / 0.13
			+ vec2(0.37, 0.71) + seed_v).r;
	float drop = smoothstep(0.72, 0.95,
			texture(macro_tex, lpos.xz / 0.030 + seed_v).r
			* texture(macro_tex, lpos.zy / 0.043
			+ vec2(0.61, 0.23)).r * 1.7);
	vec3 alb;
	float rough;
	float spec;
	vec3 back = vec3(0.0);
	vec3 emis = vec3(0.0);
	if (mode < 0.5) {
		// umbrella canopy: dyed weave in 8 sewn panels
		vec3 cp = lpos - vec3(seed_v * 3.71, seed_v * 1.93,
				seed_v * 2.87);
		float ang = atan(cp.z, cp.x);
		float panel_f = (ang / 6.28318 + 0.5) * 8.0;
		float panel = floor(panel_f);
		float pf = fract(panel_f);
		float seam_d = min(pf, 1.0 - pf);
		float seam = 1.0 - smoothstep(0.0, 0.05, seam_d);
		float rad = length(cp.xz);
		float alt = mod(panel, 2.0);
		alb = tint * mix(0.90, 1.07, alt) * mix(0.70, 1.20, lum);
		alb *= mix(0.92, 1.04, macro) * mix(0.95, 1.03, macro2);
		float fade = smoothstep(0.62, 0.95, macro);
		float grey = dot(alb, vec3(0.333));
		alb = mix(alb, vec3(grey) * 1.08 + vec3(0.03), fade * 0.22);
		alb *= 1.0 - seam * 0.38;
		float stitch = (1.0 - smoothstep(0.006, 0.016,
				abs(seam_d - 0.040)))
				* step(0.45, fract(rad / 0.045));
		alb = mix(alb, alb * 1.4 + vec3(0.04), stitch * 0.45);
		float hem = smoothstep(0.530, 0.565, rad);
		alb *= mix(1.0, 0.80, hem);
		float hem_stitch = (1.0 - smoothstep(0.004, 0.011,
				abs(rad - 0.545)))
				* step(0.4, fract(panel_f * 6.0));
		alb = mix(alb, alb * 1.4 + vec3(0.04), hem_stitch * 0.5);
		float under = 1.0 - smoothstep(-0.30, 0.05, lnormal.y);
		alb *= mix(1.0, 0.52, under);
		alb = mix(alb, alb * vec3(0.90, 0.95, 1.08), under * 0.5);
		alb *= mix(0.80, 1.0, ao);
		// rain: soaked cloth darkens, glosses, beads droplets
		alb *= mix(1.0, 0.62, wet);
		alb = mix(alb, alb * 1.25 + vec3(0.025), drop * wet * 0.40);
		rough = mix(clamp(rough_map * 0.95, 0.70, 0.95), 0.38, wet)
				- drop * wet * 0.10;
		spec = mix(0.25, 0.62, wet);
		back = alb * 0.34 * (1.0 - wet * 0.55);
	} else if (mode < 2.5) {
		// kraft shopping bag / printed label: paper fibre with
		// face-UV print (frame, diamond logo, text bars)
		alb = tint * mix(0.76, 1.16, lum);
		alb *= mix(0.93, 1.04, macro) * mix(0.96, 1.02, macro2);
		alb *= mix(0.82, 1.0, ao);
		if (print_amount > 0.5) {
			vec2 p = UV;
			vec3 ink = mode < 1.5 ? vec3(0.15, 0.33, 0.30)
					: vec3(0.60, 0.24, 0.15);
			float edge_d = min(min(p.x, 1.0 - p.x),
					min(p.y, 1.0 - p.y));
			float frame = 1.0 - smoothstep(0.006, 0.014,
					abs(edge_d - 0.075));
			float dd = abs(p.x - 0.5) * 1.35 + abs(p.y - 0.5);
			float ring = 1.0 - smoothstep(0.008, 0.018,
					abs(dd - 0.165));
			float dot_in = 1.0 - smoothstep(0.040, 0.055, dd);
			float bar_y = min(abs(p.y - 0.235), abs(p.y - 0.765));
			float bars = (1.0 - smoothstep(0.012, 0.022, bar_y))
					* step(0.30, p.x) * step(p.x, 0.70)
					* step(0.35, fract(p.x / 0.055));
			float print_m = clamp(frame + ring + dot_in
					+ bars * 0.85, 0.0, 1.0);
			alb = mix(alb, ink * mix(0.85, 1.1, lum),
					print_m * 0.82);
			// gusset fold shading near the side edges
			float fold = 1.0 - smoothstep(0.02, 0.10,
					min(p.x, 1.0 - p.x));
			alb *= 1.0 - fold * 0.16;
		}
		// damp paper darkens and loses its matte dryness
		alb *= mix(1.0, 0.80, wet);
		rough = mix(clamp(rough_map * 1.05, 0.82, 0.97), 0.52, wet);
		spec = mix(0.18, 0.45, wet);
	} else if (mode < 3.5) {
		// tortoiseshell acetate glasses frame over scratched
		// plastic grain; amber patches in dark brown
		float patch = smoothstep(0.42, 0.82,
				macro * 0.55 + macro2 * 0.60);
		vec3 amber = clamp(tint * vec3(3.4, 2.1, 1.15),
				vec3(0.0), vec3(0.85));
		alb = mix(tint * mix(0.75, 1.15, lum), amber, patch);
		float scratch = smoothstep(0.93, 0.99, lum);
		alb = mix(alb, mix(alb, vec3(0.85), 0.5), scratch * 0.35);
		alb *= mix(0.85, 1.0, ao);
		alb = mix(alb, alb * 1.3 + vec3(0.03), drop * wet * 0.5);
		rough = clamp(0.20 + rough_map * 0.20 - wet * 0.06
				- drop * wet * 0.08, 0.10, 0.45);
		spec = 0.80;
	} else {
		// sunglasses: dark dirty glass with sky sheen
		float smear = clamp((lum - 0.48) * 2.2, 0.0, 1.0);
		alb = tint * mix(0.70, 1.35, lum);
		alb = mix(alb, vec3(0.20, 0.24, 0.26),
				clamp(smear * 0.20, 0.0, 0.28));
		alb *= mix(0.82, 1.0, ao);
		rough = clamp(0.08 + rough_map * 0.22 + smear * 0.28
				- wet * 0.04, 0.05, 0.55);
		spec = 0.85;
		float fres = pow(1.0 - clamp(dot(NORMAL, VIEW),
				0.0, 1.0), 3.0);
		emis = vec3(0.45, 0.55, 0.62) * fres * 0.10
				+ vec3(0.5, 0.55, 0.6) * drop * wet * 0.06;
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(lnormal.x + 0.0001);
	float sy = sign(lnormal.y + 0.0001);
	float sz = sign(lnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 local_n = normalize(lnormal + (normalize(wn) - lnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * MODEL_MATRIX
			* vec4(local_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough, 0.04, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.4;
	SPECULAR = spec;
	BACKLIGHT = back;
	EMISSION = emis;
}
"##) }
pub fn FLOWER_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec3 season_color : source_color = vec3(1.0);
uniform float season_mix = 0.0;
uniform float seed_v = 0.0;
uniform float petal_count = 6.0;
uniform float petal_amount = 1.0;
varying vec3 wpos;
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
void fragment() {
	float u = UV.x;
	float v = UV.y;
	float ang = u * 6.2831853;
	// petal lobes around the stem axis: bright ridges, shaded grooves
	float groove = 0.5 + 0.5 * cos(ang * petal_count + seed_v * 6.2831853);
	float band = smoothstep(0.06, 0.30, v) * (1.0 - smoothstep(0.72, 0.94, v));
	vec3 alb = tint;
	alb *= mix(1.0, mix(0.85, 1.06, pow(groove, 1.4)), band * petal_amount);
	// fine veins running centre -> tip
	float vein = 0.5 + 0.5 * sin(ang * petal_count * 3.0 + seed_v * 17.0);
	alb *= mix(1.0, 0.97 + 0.05 * vein, band * petal_amount);
	// petals pale toward the tip, deepen toward the base
	alb = mix(alb, alb * 1.16 + vec3(0.035), smoothstep(0.42, 0.72, v) * band * petal_amount * 0.7);
	alb *= mix(1.0, mix(0.82, 1.0, smoothstep(0.10, 0.38, v)), petal_amount);
	// surface grain at two scales (world space, so merged blooms keep it)
	float grain = texture(macro_tex, wpos.xz / 0.055 + wpos.yy / 0.07 + seed_v).r;
	float grain2 = texture(macro_tex, wpos.zy / 0.16 + vec2(0.41, 0.13) + seed_v).r;
	alb *= mix(0.83, 1.13, grain) * mix(0.92, 1.07, grain2);
	// per-bloom variation: neighbouring flowers never share a tint
	float vary = texture(macro_tex, wpos.xz / 0.85 + wpos.yy / 1.3 + seed_v * 3.1).r;
	alb *= mix(0.85, 1.11, vary);
	alb = mix(alb, alb * vec3(1.07, 0.95, 0.92), smoothstep(0.58, 0.92, vary) * 0.55);
	// golden centre disc with speckled pollen texture
	float centre = (1.0 - smoothstep(0.15, 0.32, v)) * petal_amount;
	float speck = texture(macro_tex, wpos.xz / 0.028 + seed_v).r;
	vec3 centre_col = vec3(0.50, 0.31, 0.08) * mix(0.65, 1.30, speck);
	alb = mix(alb, centre_col, centre);
	// green sepal underside
	float sepal = smoothstep(0.76, 0.95, v) * petal_amount;
	alb = mix(alb, vec3(0.15, 0.29, 0.11) * mix(0.8, 1.15, grain), sepal * 0.85);
	// seasonal fade / snow, luminance-preserving like the foliage
	float lum = dot(alb, vec3(0.299, 0.587, 0.114));
	alb = mix(alb, season_color * (0.30 + lum * 1.55), season_mix);
	ALBEDO = alb * COLOR.rgb;
	NORMAL_MAP = texture(normal_tex, vec2(u * 8.0 + seed_v, v * 4.0)).rgb;
	NORMAL_MAP_DEPTH = 0.32;
	ROUGHNESS = clamp(0.58 + (texture(roughness_tex, vec2(u * 8.0, v * 4.0)).r - 0.7) * 0.35, 0.42, 0.9);
	AO = mix(1.0, 0.72 + 0.28 * groove, band * petal_amount);
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = 0.35;
	// thin petals glow when low sun sits behind them
	BACKLIGHT = alb * 0.45;
}
"##) }
pub fn WATER_SHADER() -> V { V::from(r##"
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_back;
uniform vec3 deep_color : source_color = vec3(0.03, 0.16, 0.26);
uniform vec3 shallow_color : source_color = vec3(0.08, 0.32, 0.42);
uniform vec3 sky_color : source_color = vec3(0.55, 0.70, 0.85);
uniform float alpha_v = 0.93;
uniform float foam_mode = 0.0;
uniform float rain_amount = 0.0;
uniform float ice_amount = 0.0;
uniform float glint = 1.0;
varying vec3 wpos;
varying vec3 wnormal;
float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1, 0)), f.x),
			mix(hash12(i + vec2(0, 1)), hash12(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float ripple_h(vec2 p, float t) {
	// two layers drifting against each other: chop, not a flow field
	return fbm(p * 2.6 + vec2(t * 0.55, t * 0.34)) * 0.65
			+ fbm(p * 5.2 - vec2(t * 0.42, -t * 0.61)) * 0.35;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec2 p = wpos.xz;
	float amp = 0.24 * (1.0 - ice_amount * 0.88);
	float e = 0.055;
	float h0 = ripple_h(p, TIME);
	vec2 grad = vec2(ripple_h(p + vec2(e, 0.0), TIME)
			- ripple_h(p - vec2(e, 0.0), TIME),
			ripple_h(p + vec2(0.0, e), TIME)
			- ripple_h(p - vec2(0.0, e), TIME)) / (2.0 * e);
	// rain rings: hashed cells, each an expanding fading circle
	float ring = 0.0;
	if (rain_amount > 0.01) {
		vec2 cell = floor(p * 3.0);
		for (int ix = -1; ix <= 1; ix++) {
			for (int iz = -1; iz <= 1; iz++) {
				vec2 c = cell + vec2(float(ix), float(iz));
				float rnd = hash12(c);
				vec2 ctr = (c + 0.15 + 0.7 * vec2(rnd,
						hash12(c + 19.7))) / 3.0;
				float age = fract(TIME * 0.55 + rnd * 7.0);
				float d = length(p - ctr);
				ring += smoothstep(0.035, 0.0, abs(d - age * 0.30))
						* (1.0 - age) * step(0.35, rnd);
			}
		}
		ring = clamp(ring, 0.0, 1.0) * rain_amount;
		grad += vec2(vnoise(p * 14.0 + TIME * 2.0) - 0.5,
				vnoise(p * 14.0 - TIME * 1.7) - 0.5) * 0.55 * rain_amount;
	}
	vec3 wn = normalize(vec3(-grad.x * amp, 1.0, -grad.y * amp));
	// side faces of the basin disc / pool box keep their own normal
	wn = normalize(mix(wnormal, wn, smoothstep(0.35, 0.85, wnormal.y)));
	float ndv = clamp(dot(wn, normalize(VIEW)), 0.0, 1.0);
	// view-space normal for the PBR specular glints
	NORMAL = normalize((VIEW_MATRIX * vec4(wn, 0.0)).xyz);
	float crest = clamp(h0 * 1.25 - 0.18, 0.0, 1.0);
	vec3 alb = mix(deep_color, shallow_color, crest * 0.75);
	float fres = pow(1.0 - ndv, 3.0);
	alb = mix(alb, sky_color, clamp(fres * 0.85, 0.0, 0.55));
	alb += sky_color * ring * 0.35;
	float alpha = alpha_v;
	// foam where the falling jets land and at the basin rim
	if (foam_mode > 0.5) {
		float r = length(UV - 0.5) * 2.0;
		float fn = fbm(p * 7.0 + vec2(TIME * 0.8, -TIME * 0.6));
		float foam = smoothstep(0.86, 0.98, r + (fn - 0.5) * 0.14)
				+ smoothstep(0.30, 0.10, r + (fn - 0.5) * 0.10) * 0.8;
		foam = clamp(foam, 0.0, 1.0) * smoothstep(0.45, 0.72, fn)
				* (1.0 - ice_amount);
		alb = mix(alb, vec3(0.90, 0.95, 0.96), foam * 0.75);
		alpha = mix(alpha, 0.97, foam);
	}
	// winter ice: pale, matte, faint cracks in the ripple field
	if (ice_amount > 0.01) {
		float crack = smoothstep(0.46, 0.5, abs(h0 - 0.5))
				* smoothstep(0.56, 0.5, abs(h0 - 0.5));
		vec3 ice_col = mix(vec3(0.72, 0.80, 0.86), sky_color, 0.35)
				* (0.92 + 0.14 * crest) - crack * 0.18;
		alb = mix(alb, ice_col, ice_amount);
		alpha = mix(alpha, 0.96, ice_amount);
	}
	ALBEDO = alb;
	ALPHA = alpha;
	ROUGHNESS = mix(clamp(0.42 - crest * 0.24, 0.16, 0.42)
			+ ring * 0.15, 0.55, ice_amount);
	SPECULAR = 0.38;
	METALLIC = 0.0;
	// sky tint guarantee: env reflection alone is weak in the
	// Compatibility renderer, so fresnel carries the evening colour
	EMISSION = sky_color * fres * 0.08 * glint * (1.0 - ice_amount * 0.7);
}
"##) }
pub fn WATER_FALL_SHADER() -> V { V::from(r##"
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_back;
uniform vec3 sky_color : source_color = vec3(0.55, 0.70, 0.85);
uniform float rain_amount = 0.0;
uniform float ice_amount = 0.0;
varying vec3 wpos;
float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1, 0)), f.x),
			mix(hash12(i + vec2(0, 1)), hash12(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
void fragment() {
	float flow = TIME * 2.9 * (1.0 - ice_amount);
	float n = fbm(vec2((wpos.x + wpos.z) * 9.0, wpos.y * 2.2 + flow))
			* 0.7 + fbm(vec2((wpos.x - wpos.z) * 17.0,
			wpos.y * 4.5 + flow * 1.6)) * 0.3;
	float streak = smoothstep(0.42, 0.82, n);
	vec3 alb = mix(sky_color * 0.75 + vec3(0.10, 0.22, 0.30),
			vec3(0.94, 0.98, 1.0), streak);
	alb = mix(alb, vec3(0.80, 0.87, 0.92), ice_amount * 0.8);
	ALBEDO = alb;
	ALPHA = clamp(0.10 + streak * 0.68 + rain_amount * 0.08
			+ ice_amount * 0.25, 0.0, 0.92);
	ROUGHNESS = mix(0.12, 0.5, ice_amount);
	SPECULAR = 0.6;
	EMISSION = sky_color * 0.22 * (1.0 - ice_amount * 0.6);
}
"##) }
pub fn FLAME_SHADER() -> V { V::from(r##"
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_back, unshaded;
uniform float glow_boost = 1.0;
uniform float rain_amount = 0.0;
varying float phase;
varying float flick;
float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1, 0)), f.x),
			mix(hash12(i + vec2(0, 1)), hash12(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
void vertex() {
	vec3 origin = (MODEL_MATRIX * vec4(0.0, 0.0, 0.0, 1.0)).xyz;
	phase = origin.x * 1.71 + origin.z * 2.33;
	float h = 1.0 - UV.y;
	// taper the tip, sway it, stretch it with the flicker
	VERTEX.xz *= 1.0 - 0.34 * smoothstep(0.40, 1.0, h);
	VERTEX.x += (sin(TIME * 6.3 + phase)
			+ 0.6 * sin(TIME * 11.7 + phase * 1.7)) * 0.013 * h * h;
	VERTEX.z += cos(TIME * 5.1 + phase) * 0.011 * h * h;
	VERTEX.y *= 1.0 + 0.07 * sin(TIME * 9.3 + phase) * h;
	flick = 0.92 + 0.10 * sin(TIME * 13.0 + phase)
			+ 0.08 * sin(TIME * 23.7 + phase * 2.9);
}
void fragment() {
	float h = 1.0 - UV.y;
	float ndv = abs(dot(normalize(NORMAL), normalize(VIEW)));
	// rising tongues: noise scrolls toward the tip
	float n = fbm(vec2(UV.x * 7.0 + phase, UV.y * 2.6 + TIME * 1.55))
			* 0.72 + fbm(vec2(UV.x * 15.0 - phase,
			UV.y * 5.5 + TIME * 2.6)) * 0.28;
	float body = smoothstep(1.04, 0.60,
			h * (1.0 + rain_amount * 0.38) + (0.5 - n) * 0.46
			+ (1.0 - ndv) * 0.34);
	body *= 0.72 + 0.28 * smoothstep(0.0, 0.14, h);
	float heat = clamp(1.18 - h * 1.30 + (n - 0.5) * 0.60
			+ ndv * 0.22 - rain_amount * 0.12, 0.0, 1.0);
	vec3 col = mix(vec3(0.52, 0.07, 0.01), vec3(1.0, 0.36, 0.04),
			smoothstep(0.05, 0.42, heat));
	col = mix(col, vec3(1.0, 0.72, 0.20), smoothstep(0.42, 0.72, heat));
	col = mix(col, vec3(1.0, 0.96, 0.80), smoothstep(0.78, 0.99, heat));
	// faint blue root where the flame leaves the cup
	col = mix(mix(vec3(0.22, 0.34, 0.92), col, 0.55), col,
			smoothstep(0.02, 0.18, h));
	ALBEDO = col * glow_boost * flick;
	ALPHA = body * 0.97;
}
"##) }
pub fn SNOW_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1, 0)), f.x),
			mix(hash12(i + vec2(0, 1)), hash12(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float snow_height(vec2 p) {
	return fbm(p * 0.55) * 0.75 + vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec2 p = wpos.xz;
	float drift = fbm(p * 0.55);
	float grain = vnoise(p * 22.0 + 4.7);
	// trampled lanes: noise stretched along z packs grey-blue
	float trample = fbm(vec2(p.x * 0.38, p.y * 1.35) + 7.7);
	float packed = smoothstep(0.56, 0.80, trample);
	// footprint ovals in staggered rows, mostly inside the
	// packed lanes so they read as a walked-on path
	float row = floor(p.y / 0.62);
	float fx = p.x + mod(row, 2.0) * 0.17;
	vec2 fcell = vec2(floor(fx / 0.34), row);
	vec2 flocal = vec2(fract(fx / 0.34) - 0.5,
			fract(p.y / 0.62) - 0.5);
	float fell = length(flocal * vec2(1.9, 1.0));
	float foot = (1.0 - smoothstep(0.16, 0.30, fell))
			* step(0.42, hash12(fcell * 1.37 + 3.1))
			* (0.25 + 0.75 * packed);
	// drift normal from the height gradient
	float e = 0.07;
	float h0 = snow_height(p);
	float hx = snow_height(p + vec2(e, 0.0));
	float hz = snow_height(p + vec2(0.0, e));
	vec3 dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
			-(hz - h0) / e * 0.30));
	float top = smoothstep(0.30, 0.78, wnormal.y);
	float drift_n = smoothstep(0.22, 0.78, drift);
	vec3 alb = mix(vec3(0.34, 0.41, 0.55), vec3(0.52, 0.56, 0.62),
			drift_n);
	alb *= 0.95 + grain * 0.08;
	// hollows hold blue shadow; packed snow and footprints go
	// greyer and bluer still
	float hollow = smoothstep(0.60, 0.28, drift);
	alb = mix(alb, shade_tint * 0.50, hollow * 0.45);
	alb = mix(alb, vec3(0.32, 0.39, 0.52), packed * 0.50);
	alb = mix(alb, shade_tint * 0.44, foot * 0.55);
	// patch sides / strip edges: icy blue-grey cut face
	alb = mix(shade_tint * 0.48, alb, top);
	ALBEDO = alb;
	// icy crust patches shine; fresh snow stays matte
	float crust = smoothstep(0.58, 0.82, fbm(p * 0.9 + 31.0));
	ROUGHNESS = mix(0.68, 0.38, crust) + foot * 0.15;
	SPECULAR = 0.42;
	NORMAL = normalize(mix(NORMAL,
			normalize(mat3(VIEW_MATRIX) * dn), top));
	BACKLIGHT = shade_tint * 0.16;
	// crystal glints: sparse cells flash when their random
	// facet aligns between sun and camera, fading with distance
	vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
	float dist = length(to_cam);
	vec3 view_dir = to_cam / max(dist, 0.001);
	vec2 cell = floor(p * 55.0);
	float hc = hash12(cell);
	vec3 facet = normalize(dn + vec3(hash12(cell + 17.0) - 0.5,
			hash12(cell + 29.0) - 0.5,
			hash12(cell + 43.0) - 0.5) * 1.1);
	vec3 hv = normalize(normalize(sun_dir) + view_dir);
	float glint = pow(max(dot(facet, hv), 0.0), 80.0)
			* step(0.92, hc) * sparkle_amount * top
			* exp(-dist * 0.05);
	EMISSION = sparkle_color * glint * 2.4;
}
"##) }
pub fn DEADWOOD_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform float mode = 0.0;
uniform float ring_count = 9.0;
uniform float tile_m = 0.6;
uniform float normal_strength = 0.85;
uniform float snow_amount = 0.0;
uniform float leaf_amt = 0.05;
uniform float wet = 0.0;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
float dw_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float dw_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(dw_hash12(i), dw_hash12(i + vec2(1, 0)), f.x),
			mix(dw_hash12(i + vec2(0, 1)), dw_hash12(i + vec2(1, 1)), f.x), f.y);
}
float dw_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * dw_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float dw_snow_height(vec2 p) {
	return dw_fbm(p * 0.55) * 0.75 + dw_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 alb;
	float ao = 1.0;
	float rough = 0.88;
	float groove = 0.0;
	if (mode < 0.5) {
		// bark: triplanar photographed bark, grooves running
		// along the stump height / log length by projection
		vec3 an = abs(wnormal);
		vec3 blend = pow(an, vec3(6.0));
		blend /= blend.x + blend.y + blend.z;
		vec2 uvx = wpos.zy / tile_m;
		vec2 uvy = wpos.xz / tile_m;
		vec2 uvz = wpos.xy / tile_m;
		alb = texture(albedo_tex, uvx).rgb * blend.x
				+ texture(albedo_tex, uvy).rgb * blend.y
				+ texture(albedo_tex, uvz).rgb * blend.z;
		ao = texture(ao_tex, uvx).r * blend.x
				+ texture(ao_tex, uvy).r * blend.y
				+ texture(ao_tex, uvz).r * blend.z;
		rough = texture(roughness_tex, uvx).r * blend.x
				+ texture(roughness_tex, uvy).r * blend.y
				+ texture(roughness_tex, uvz).r * blend.z;
		alb *= vec3(0.84, 0.79, 0.72);
		float macro = texture(macro_tex, wpos.xz / 3.1 + wpos.yy / 5.3).r;
		alb *= mix(0.78, 1.10, macro);
		// moss creeping up the shaded foot, soil dirt at the base
		float moss_n = texture(macro_tex, wpos.xz / 1.3 + wpos.yy / 2.1).r;
		float moss = smoothstep(0.30, 0.62, moss_n)
				* (1.0 - smoothstep(0.05, 0.42, wpos.y))
				* smoothstep(0.75, 0.15, wnormal.y);
		alb = mix(alb, vec3(0.13, 0.20, 0.09) * (0.6 + macro), moss * 0.65);
		float dirt = 1.0 - smoothstep(0.0, 0.30, wpos.y);
		alb = mix(alb, alb * vec3(0.58, 0.50, 0.40), dirt * 0.55);
		groove = smoothstep(0.78, 0.38, ao);
		vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
		vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
		vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
		float sx = sign(wnormal.x + 0.0001);
		float sy = sign(wnormal.y + 0.0001);
		float sz = sign(wnormal.z + 0.0001);
		vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
				+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
				+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
		vec3 world_n = normalize(wnormal
				+ (normalize(wn) - wnormal) * normal_strength);
		NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	} else {
		// inner wood: UV = (radial fraction, angle),
		// UV2 = (cut-face factor, axis fraction), baked per
		// vertex in _deadwood_mesh so merging keeps them
		float r = clamp(UV.x, 0.0, 1.15);
		float ang = UV.y * 6.2831853;
		vec2 dir = vec2(cos(ang), sin(ang));
		float cut = clamp(UV2.x, 0.0, 1.0);
		float axis = UV2.y;
		float macro = texture(macro_tex, wpos.xz / 2.7 + wpos.yy / 4.3).r;
		// cut face: growth rings with wobble, latewood bands,
		// dark pith, radial checks, shadowed rim
		float wob = dw_fbm(dir * 2.3 + vec2(r * 3.1, r * 1.7));
		float phase = r * ring_count + (wob - 0.5) * 1.1;
		float ring = fract(phase);
		float late = smoothstep(0.52, 0.88, ring)
				* (1.0 - smoothstep(0.90, 1.0, ring));
		vec3 early = vec3(0.75, 0.61, 0.43);
		vec3 late_c = vec3(0.39, 0.25, 0.14);
		vec3 cut_col = mix(early, late_c, late);
		float speckle = dw_vnoise(dir * 16.0 + vec2(r * 34.0, axis * 8.0));
		cut_col *= 0.88 + speckle * 0.24;
		cut_col = mix(cut_col, vec3(0.30, 0.20, 0.12),
				(1.0 - smoothstep(0.02, 0.10, r)) * 0.8);
		float check = pow(abs(sin(ang * 3.5 + wob * 4.0)), 36.0)
				* smoothstep(0.18, 0.75, r);
		cut_col *= 1.0 - check * 0.55;
		cut_col *= 1.0 - smoothstep(0.88, 1.05, r) * 0.38;
		groove = late * 0.6 + check * 0.5;
		// debarked side: longitudinal weathered streaks
		float streak = dw_fbm(dir * 9.0 + vec2(axis * 1.4, axis * -0.9));
		float streak2 = dw_vnoise(dir * 26.0 + vec2(axis * 5.0));
		vec3 side_col = mix(vec3(0.47, 0.38, 0.28),
				vec3(0.66, 0.55, 0.41), streak);
		side_col *= 0.86 + streak2 * 0.28;
		alb = mix(side_col, cut_col, cut);
		// sun-bleached grey weathering over the whole piece
		float lum = dot(alb, vec3(0.299, 0.587, 0.114));
		alb = mix(alb, vec3(lum) * vec3(1.04, 0.99, 0.92),
				0.30 + macro * 0.22);
		alb *= mix(0.82, 1.08, macro);
		// moss on the shaded side, damp darkening at the foot
		float moss_n = texture(macro_tex, wpos.xz / 1.3 + wpos.yy / 2.1).r;
		float moss = smoothstep(0.34, 0.66, moss_n)
				* (1.0 - smoothstep(0.05, 0.40, wpos.y))
				* smoothstep(0.65, 0.10, wnormal.y) * (1.0 - cut);
		alb = mix(alb, vec3(0.14, 0.21, 0.10) * (0.6 + macro), moss * 0.6);
		float dirt = 1.0 - smoothstep(0.0, 0.26, wpos.y);
		alb = mix(alb, alb * vec3(0.60, 0.52, 0.42), dirt * 0.5);
		ao = 1.0 - groove * 0.35 - dirt * 0.25;
		rough = 0.86;
	}
	// autumn: fallen-leaf shadow mottling on the up faces
	float leaf_patch = dw_fbm(wpos.xz * 6.5 + 3.7);
	float leaf = leaf_amt * smoothstep(0.42, 0.78, leaf_patch)
			* smoothstep(0.25, 0.75, wnormal.y);
	alb = mix(alb, vec3(0.38, 0.23, 0.10), leaf * 0.45);
	// rain soaks the deadwood darker and glossier
	alb *= 1.0 - wet * 0.28;
	rough = mix(rough, 0.42, wet * 0.7);
	// winter snow cap on up-facing wood, shared drift field;
	// lodges in bark grooves / latewood bands longest
	float dw_cover = 0.0;
	float dw_crust = 0.0;
	float dw_top = smoothstep(0.22, 0.62, wnormal.y);
	vec3 dw_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001) {
		vec2 sp = wpos.xz;
		float drift = dw_fbm(sp * 0.55);
		float grain = dw_vnoise(sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = dw_snow_height(sp);
		float hx = dw_snow_height(sp + vec2(e, 0.0));
		float hz = dw_snow_height(sp + vec2(0.0, e));
		dw_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 snow_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n);
		snow_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		snow_alb = mix(snow_alb, shade_tint * 0.50, hollow * 0.45);
		snow_alb *= 1.16;
		dw_crust = smoothstep(0.58, 0.82, dw_fbm(sp * 0.9 + 31.0));
		float cap = 0.50 + smoothstep(0.30, 0.62,
				drift * 0.75 + dw_vnoise(sp * 3.0) * 0.35) * 0.57;
		dw_cover = snow_amount * dw_top * clamp(
				cap + groove * 0.45, 0.0, 1.0);
		alb = mix(alb, alb * vec3(0.74, 0.78, 0.90),
				snow_amount * dw_top * (1.0 - dw_cover) * 0.50);
		alb = mix(alb, snow_alb, dw_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	ROUGHNESS = clamp(rough, 0.35, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = mix(0.25, 0.5, wet * 0.6);
	if (dw_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * dw_dn),
				dw_cover * dw_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, dw_crust),
				dw_cover);
		SPECULAR = mix(SPECULAR, 0.42, dw_cover);
		BACKLIGHT = shade_tint * 0.14 * dw_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = dw_hash12(cell);
		vec3 facet = normalize(dw_dn + vec3(
				dw_hash12(cell + 17.0) - 0.5,
				dw_hash12(cell + 29.0) - 0.5,
				dw_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * dw_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn MUSHROOM_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform float mode = 0.0;
uniform float snow_amount = 0.0;
uniform float leaf_amt = 0.05;
uniform float wet = 0.0;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
varying float seed;
float mu_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float mu_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mu_hash12(i), mu_hash12(i + vec2(1, 0)), f.x),
			mix(mu_hash12(i + vec2(0, 1)), mu_hash12(i + vec2(1, 1)), f.x), f.y);
}
float mu_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * mu_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float mu_snow_height(vec2 p) {
	return mu_fbm(p * 0.55) * 0.75 + mu_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	seed = mu_hash12(floor(MODEL_MATRIX[3].xz * 3.7));
}
void fragment() {
	vec2 planar = UV;
	float r = clamp(UV2.x, 0.0, 1.15);
	float h = clamp(UV2.y, 0.0, 1.0);
	float ang = atan(planar.y, planar.x);
	float macro = texture(macro_tex, wpos.xz / 2.3 + wpos.yy / 3.9).r;
	vec3 alb;
	float ao = 1.0;
	float rough = 0.8;
	float groove = 0.0;
	if (mode > 0.5) {
		// cap: deep red centre -> orange rim, per-mushroom
		// tint drift so the scatter is not clones
		vec3 deep = mix(vec3(0.42, 0.06, 0.05),
				vec3(0.55, 0.10, 0.06), seed);
		vec3 mid = mix(vec3(0.66, 0.12, 0.07),
				vec3(0.74, 0.20, 0.09), seed);
		vec3 rim = vec3(0.80, 0.32, 0.15);
		alb = mix(deep, mid, smoothstep(0.05, 0.55, r));
		alb = mix(alb, rim, smoothstep(0.62, 1.0, r));
		// radial fibre streaks + damp mottling
		float streak = mu_fbm(vec2(ang * 9.0 + seed * 40.0, r * 3.0));
		alb *= 0.90 + streak * 0.20;
		float damp = mu_fbm(planar * 3.4 + seed * 17.0);
		alb *= mix(0.82, 1.06, damp);
		// cream warts: jittered cells in planar space,
		// sparser and smaller toward the rim
		vec2 gp = planar * 3.1 + seed * 23.0;
		vec2 cell = floor(gp);
		vec2 ctr = cell + 0.5 + (vec2(mu_hash12(cell + 3.1),
				mu_hash12(cell + 7.7)) - 0.5) * 0.7;
		float cd = length(gp - ctr);
		float wart_r = mix(0.30, 0.16, r)
				* (0.6 + mu_hash12(cell + 11.3) * 0.8);
		float wart = (1.0 - smoothstep(wart_r * 0.55, wart_r, cd))
				* step(0.30, mu_hash12(cell + 5.9))
				* (1.0 - smoothstep(0.90, 1.02, r));
		vec3 wart_col = vec3(0.90, 0.85, 0.72)
				* (0.85 + mu_vnoise(planar * 26.0) * 0.3);
		alb = mix(alb, wart_col, wart * 0.92);
		ao = 1.0 - wart * 0.18;
		// moist sheen: glossy damp patches, warts stay matte
		rough = mix(0.46, 0.24, smoothstep(0.45, 0.75, damp));
		rough = mix(rough, 0.85, wart);
		// darkened rim edge where cap meets the gills
		alb *= 1.0 - smoothstep(0.93, 1.05, r) * 0.30;
		groove = wart * 0.5;
	} else {
		// stem + gills share surface 0; the gill disc is
		// the down-facing part at cap radius
		float gill = smoothstep(-0.12, -0.55, wnormal.y)
				* smoothstep(0.30, 0.55, r);
		// stem: cream fibres running up, soil at the foot,
		// a faint ring band under the cap
		float fibre = mu_fbm(vec2(ang * 11.0 + seed * 31.0, h * 2.2));
		float fibre2 = mu_vnoise(vec2(ang * 34.0, h * 6.0));
		vec3 stem = mix(vec3(0.72, 0.64, 0.50),
				vec3(0.90, 0.84, 0.71), fibre);
		stem *= 0.90 + fibre2 * 0.18;
		float ring_band = smoothstep(0.10, 0.0, abs(h - 0.52));
		stem *= 1.0 - ring_band * 0.16;
		float dirt = 1.0 - smoothstep(0.02, 0.30, h);
		stem = mix(stem, vec3(0.38, 0.29, 0.19), dirt * 0.55);
		// gills: radial plates, cream edges over tan grooves,
		// darker toward the stem
		float plate = 0.5 + 0.5 * sin(ang * 84.0 + seed * 20.0);
		float plate2 = 0.5 + 0.5 * sin(ang * 42.0 + 1.7);
		vec3 gill_col = mix(vec3(0.55, 0.44, 0.32),
				vec3(0.88, 0.80, 0.66),
				pow(plate, 1.6) * 0.75 + plate2 * 0.25);
		gill_col *= mix(0.72, 1.0, smoothstep(0.35, 0.95, r));
		alb = mix(stem, gill_col, gill);
		ao = mix(1.0 - dirt * 0.30,
				0.55 + pow(plate, 1.6) * 0.40, gill);
		rough = mix(0.82, 0.92, gill);
		groove = gill * (1.0 - plate) * 0.6;
	}
	alb *= mix(0.86, 1.08, macro);
	// autumn: fallen-leaf shadow mottling on the up faces
	float leaf_patch = mu_fbm(wpos.xz * 6.5 + 3.7);
	float leaf = leaf_amt * smoothstep(0.42, 0.78, leaf_patch)
			* smoothstep(0.25, 0.75, wnormal.y);
	alb = mix(alb, vec3(0.38, 0.23, 0.10), leaf * 0.45);
	// rain: cap turns dark and glossy, stem soaks through
	alb *= 1.0 - wet * (mode > 0.5 ? 0.30 : 0.22);
	rough = mix(rough, mode > 0.5 ? 0.14 : 0.45, wet * 0.75);
	// winter snow cap on up-facing parts, shared drift field
	float mu_cover = 0.0;
	float mu_crust = 0.0;
	float mu_top = smoothstep(0.22, 0.62, wnormal.y);
	vec3 mu_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001) {
		vec2 sp = wpos.xz;
		float drift = mu_fbm(sp * 0.55);
		float grain = mu_vnoise(sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = mu_snow_height(sp);
		float hx = mu_snow_height(sp + vec2(e, 0.0));
		float hz = mu_snow_height(sp + vec2(0.0, e));
		mu_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 snow_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n);
		snow_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		snow_alb = mix(snow_alb, shade_tint * 0.50, hollow * 0.45);
		snow_alb *= 1.16;
		mu_crust = smoothstep(0.58, 0.82, mu_fbm(sp * 0.9 + 31.0));
		float cap_amt = 0.62 + smoothstep(0.30, 0.62,
				drift * 0.75 + mu_vnoise(sp * 3.0) * 0.35) * 0.45;
		mu_cover = snow_amount * mu_top * clamp(
				cap_amt + groove * 0.35, 0.0, 1.0);
		alb = mix(alb, alb * vec3(0.74, 0.78, 0.90),
				snow_amount * mu_top * (1.0 - mu_cover) * 0.50);
		alb = mix(alb, snow_alb, mu_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	ROUGHNESS = clamp(rough, 0.08, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = mix(mode > 0.5 ? 0.55 : 0.30, 0.65, wet * 0.6);
	if (mu_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * mu_dn),
				mu_cover * mu_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, mu_crust),
				mu_cover);
		SPECULAR = mix(SPECULAR, 0.42, mu_cover);
		BACKLIGHT = shade_tint * 0.14 * mu_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = mu_hash12(cell);
		vec3 facet = normalize(mu_dn + vec3(
				mu_hash12(cell + 17.0) - 0.5,
				mu_hash12(cell + 29.0) - 0.5,
				mu_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * mu_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn PROP_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float mode = 0.0;
// winter prop-top snow (batch 49): drift cap on crate lids /
// barrel lids / drum tops / pot rims, snow held in the plank
// seams, frozen sheen where it wears thin. snow_amount is 0
// outside winter, so other seasons are untouched. Same
// world-space drift / glint field as the ground snow
// (batches 44-48); sun_dir / sparkle / shade follow the day
// cycle in _update_daylight.
uniform float snow_amount = 0.0;
uniform float snow_strength = 1.0;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
float hash1(float n) {
	return fract(sin(n * 127.1) * 43758.5453);
}
float p_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float p_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(p_hash12(i), p_hash12(i + vec2(1, 0)), f.x),
			mix(p_hash12(i + vec2(0, 1)), p_hash12(i + vec2(1, 1)), f.x), f.y);
}
float p_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * p_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float p_snow_height(vec2 p) {
	return p_fbm(p * 0.55) * 0.75 + p_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	float cap = smoothstep(0.62, 0.88, an.y);
	vec2 guv;
	if (mode < 0.5) {
		// crate: grain horizontal on the sides, along x on top
		float horiz = an.x > an.z ? wpos.z : wpos.x;
		guv = mix(vec2(horiz, wpos.y), wpos.xz, cap) / 0.8;
	} else if (mode < 1.5) {
		// barrel: cylinder side UV is the top half of V
		float v = clamp(UV.y * 2.0, 0.0, 1.0);
		guv = mix(vec2(v * 1.1, UV.x * 2.4),
			vec2(UV.x * 1.4, UV.y * 1.4), cap);
	} else {
		// drum / pot: triplanar-ish by dominant axis
		vec2 uvx = wpos.zy / 0.55;
		vec2 uvy = wpos.xz / 0.55;
		vec2 uvz = wpos.xy / 0.55;
		vec3 blend = pow(an, vec3(6.0));
		blend /= blend.x + blend.y + blend.z;
		guv = uvx * blend.x + uvy * blend.y + uvz * blend.z;
	}
	vec3 tex = texture(albedo_tex, guv).rgb;
	float ao = texture(ao_tex, guv).r;
	float rough_tex = texture(roughness_tex, guv).r;
	float macro = texture(macro_tex, wpos.xz / 1.9 + wpos.yy / 2.6).r;
	vec3 alb = tex * tint * mix(0.88, 1.08, macro);
	float rough = clamp(rough_tex * 1.05, 0.45, 1.0);
	float metal = 0.0;
	float joint = 0.0;
	if (mode < 0.5) {
		// plank rows: dark seam + per-row tint (sides), plank
		// seams across the lid (top)
		float row_coord = mix(wpos.y, wpos.z, cap) / 0.155;
		float row = floor(row_coord);
		float f = fract(row_coord);
		float seam = 1.0 - smoothstep(0.0, 0.055, min(f, 1.0 - f));
		alb *= mix(0.82, 1.12, hash1(row * 3.7 + 11.0));
		alb *= 1.0 - seam * 0.55;
		joint = seam;
		rough = mix(rough, 0.95, seam);
		// scuffed pale wear along each plank's lower edge
		float wear = smoothstep(0.10, 0.02, f) * (1.0 - cap);
		alb = mix(alb, alb * 1.25 + vec3(0.03), wear * 0.35);
	} else if (mode < 1.5) {
		float v = clamp(UV.y * 2.0, 0.0, 1.0);
		float stave_coord = UV.x * 14.0;
		float stave = floor(stave_coord);
		float sf = fract(stave_coord);
		float seam = (1.0 - smoothstep(0.0, 0.06, min(sf, 1.0 - sf)))
			* (1.0 - cap);
		alb *= mix(0.80, 1.14, hash1(stave * 5.3 + 4.0));
		alb *= 1.0 - seam * 0.6;
		// damp darkening toward the foot, pale worn belly
		alb *= mix(1.0, 0.72, smoothstep(0.70, 1.0, v));
		alb *= 1.0 + 0.10 * exp(-pow((v - 0.52) * 4.0, 2.0));
		// lid: plank seams + dark rim ring
		float lid_seam = 1.0 - smoothstep(0.0, 0.03,
			abs(fract(UV.y * 5.0) - 0.5) * 0.2);
		float rim = smoothstep(0.40, 0.48, length(UV - 0.5));
		alb *= mix(1.0, 0.62, cap * max(lid_seam * 0.7, rim));
		joint = cap * max(lid_seam * 0.85, rim * 0.45);
	} else if (mode < 2.5) {
		// steel drum: orange paint, white band by world height,
		// chips and rust where the paint photo is worn through
		float lum = tex.r;
		vec3 paint = tint * mix(0.82, 1.02, lum) * mix(0.92, 1.04, macro);
		float band = smoothstep(0.32, 0.37, wpos.y)
			* (1.0 - smoothstep(0.50, 0.55, wpos.y));
		vec3 white = vec3(0.86, 0.84, 0.80) * mix(0.85, 1.0, lum);
		alb = mix(paint, white, band * (1.0 - cap));
		float chip = clamp(smoothstep(0.55, 0.78, lum)
			* smoothstep(0.42, 0.72, macro) * 1.5, 0.0, 0.65);
		vec3 rust = vec3(0.36, 0.20, 0.11) * mix(0.8, 1.15, macro);
		alb = mix(alb, rust, chip);
		alb *= mix(0.78, 1.0, smoothstep(0.0, 0.22, wpos.y));
		rough = mix(0.42, 0.9, chip);
		metal = mix(0.35, 0.05, chip);
	} else {
		// terracotta pot: plaster grain tinted clay, cream band
		// with a diamond row (cylinder UV), dark soil-line inside
		float v = clamp(UV.y * 2.0, 0.0, 1.0);
		float lum = dot(tex, vec3(0.299, 0.587, 0.114));
		alb = tint * mix(0.72, 1.18, lum) * mix(0.90, 1.06, macro);
		float band = smoothstep(0.16, 0.21, v)
			* (1.0 - smoothstep(0.40, 0.45, v)) * (1.0 - cap);
		vec3 cream = vec3(0.84, 0.76, 0.60) * mix(0.85, 1.05, lum);
		alb = mix(alb, cream, band * 0.9);
		float dia = abs(fract(UV.x * 10.0) - 0.5)
			+ abs(v - 0.305) * 3.2;
		float print_m = (1.0 - smoothstep(0.10, 0.17, dia)) * band;
		alb = mix(alb, tint * 0.55, print_m * 0.85);
		// water staining low on the pot, pale salt bloom
		alb *= mix(1.0, 0.74, smoothstep(0.65, 1.0, v));
		alb = mix(alb, vec3(0.80, 0.76, 0.68),
			smoothstep(0.62, 0.85, macro) * 0.22 * (1.0 - cap));
		rough = 0.88;
	}
	float pr_cover = 0.0;
	float pr_crust = 0.0;
	float pr_top = smoothstep(0.45, 0.85, abs(wnormal.y));
	vec3 pr_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// untouched props hold a thick drift cap; seams and
		// dark grain cracks keep their snow where the cap
		// thins, and the bare top reads frozen-damp
		vec2 sp = wpos.xz;
		float drift = p_fbm(sp * 0.55);
		float grain = p_vnoise(sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = p_snow_height(sp);
		float hx = p_snow_height(sp + vec2(e, 0.0));
		float hz = p_snow_height(sp + vec2(0.0, e));
		pr_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 pr_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n) * 1.16;
		pr_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		pr_alb = mix(pr_alb, shade_tint * 0.58, hollow * 0.45);
		pr_crust = smoothstep(0.58, 0.82, p_fbm(sp * 0.9 + 31.0));
		float joint_snow = max(joint,
				smoothstep(0.78, 0.38, ao) * 0.55);
		float board = 0.72 + smoothstep(0.28, 0.60,
				drift * 0.75 + macro * 0.35) * 0.26;
		pr_cover = snow_amount * snow_strength * pr_top * clamp(
				board + joint_snow * (0.55 + 0.45 * drift_n),
				0.0, 1.0);
		alb = mix(alb, alb * vec3(0.74, 0.78, 0.90),
				snow_amount * pr_top * (1.0 - pr_cover) * 0.50);
		alb = mix(alb, pr_alb, pr_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tn = texture(normal_tex, guv).rgb * 2.0 - 1.0;
	NORMAL_MAP = tn * 0.5 + 0.5;
	NORMAL_MAP_DEPTH = 0.55 * (1.0 - pr_cover * 0.85);
	ROUGHNESS = rough;
	METALLIC = metal * (1.0 - pr_cover);
	AO = mix(ao, 1.0, 0.35);
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = 0.35;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wears off the top
		float damp = pr_top * (1.0 - pr_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.55);
		SPECULAR = mix(SPECULAR, 0.55, damp * 0.6);
	}
	if (pr_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * pr_dn),
				pr_cover * pr_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, pr_crust),
				pr_cover);
		SPECULAR = mix(SPECULAR, 0.42, pr_cover);
		BACKLIGHT = shade_tint * 0.14 * pr_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = p_hash12(cell);
		vec3 facet = normalize(pr_dn + vec3(
				p_hash12(cell + 17.0) - 0.5,
				p_hash12(cell + 29.0) - 0.5,
				p_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * pr_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn CAN_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D paint_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D paint_ao : repeat_enable, filter_linear_mipmap;
uniform sampler2D paint_rough : repeat_enable, filter_linear_mipmap;
uniform sampler2D paint_normal : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float seed_v = 0.0;
varying vec3 wpos;
varying vec3 wnormal;
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / 0.38 + seed_v;
	vec2 uvy = wpos.xz / 0.38 + seed_v;
	vec2 uvz = wpos.xy / 0.38 + seed_v;
	float lum = texture(paint_tex, uvx).r * blend.x
			+ texture(paint_tex, uvy).r * blend.y
			+ texture(paint_tex, uvz).r * blend.z;
	float ao = texture(paint_ao, uvx).r * blend.x
			+ texture(paint_ao, uvy).r * blend.y
			+ texture(paint_ao, uvz).r * blend.z;
	float rough_tex = texture(paint_rough, uvx).r * blend.x
			+ texture(paint_rough, uvy).r * blend.y
			+ texture(paint_rough, uvz).r * blend.z;
	float macro = texture(macro_tex, wpos.xz / 0.9 + wpos.yy / 1.3
			+ seed_v).r;
	// printed label: vivid colour, faint mottle, sparse chips
	// where bare tin shows through
	vec3 label = tint * mix(0.88, 1.02, lum) * mix(0.95, 1.04, macro);
	label *= mix(0.94, 1.0, ao);
	// CylinderMesh side UVs occupy only the top half of V
	// (caps live in the bottom half), so remap to 0..1
	float v = UV.y * 2.0;
	// cream centre band with darker pinstripes (symmetric in v,
	// so cylinder UV direction does not matter)
	float band = smoothstep(0.345, 0.375, v)
			* (1.0 - smoothstep(0.625, 0.655, v));
	vec3 cream = vec3(0.86, 0.79, 0.64) * mix(0.90, 1.02, lum)
			* mix(0.96, 1.0, ao);
	vec3 alb = mix(label, cream, band);
	float pin = (1.0 - smoothstep(0.004, 0.014, abs(v - 0.325)))
			+ (1.0 - smoothstep(0.004, 0.014, abs(v - 0.675)));
	alb = mix(alb, tint * 0.55, clamp(pin, 0.0, 1.0) * 0.85);
	// small diamond row printed on the cream band
	float dia = abs(fract(UV.x * 8.0 + seed_v) - 0.5)
			+ abs(v - 0.5) * 2.6;
	float print_m = (1.0 - smoothstep(0.10, 0.16, dia)) * band;
	alb = mix(alb, tint * 0.8, print_m * 0.8);
	// bare silver rims top and bottom, lid with pressed rings
	float rim = (1.0 - smoothstep(0.055, 0.085, v))
			+ smoothstep(0.915, 0.945, v);
	float cap = smoothstep(0.62, 0.88, abs(wnormal.y));
	float ring_r = length(UV - 0.5);
	float rings = 0.92 + 0.08 * sin(ring_r * 90.0);
	vec3 silver = vec3(0.78, 0.80, 0.82) * mix(0.85, 1.05, lum)
			* mix(0.92, 1.0, ao);
	alb = mix(alb, silver, clamp(rim, 0.0, 1.0) * (1.0 - cap));
	alb = mix(alb, silver * rings, cap);
	// chips to bare tin, never a ruined can
	float chip = smoothstep(0.62, 0.80, lum)
			* smoothstep(0.52, 0.78, macro);
	chip = clamp(chip * 1.1, 0.0, 0.45) * (1.0 - cap);
	alb = mix(alb, silver * 0.9, chip);
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(paint_normal, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(paint_normal, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(paint_normal, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal
			+ (normalize(wn) - wnormal) * 0.28);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	float metal_zone = max(clamp(rim, 0.0, 1.0), cap);
	ROUGHNESS = clamp(mix(0.36 + (rough_tex - 0.6) * 0.3, 0.30,
			metal_zone), 0.16, 0.85);
	METALLIC = mix(mix(0.45, 0.08, band), 0.85, metal_zone);
	METALLIC = mix(METALLIC, 0.85, chip);
	AO = mix(ao, 1.0, 0.4);
	AO_LIGHT_AFFECT = 0.45;
	SPECULAR = 0.6;
}
"##) }
pub fn LAMPSHADE_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float tile_m = 0.35;
uniform float normal_strength = 0.7;
uniform float lit = 0.0;
// winter snow on the shade's top face (batch 50): the caps above
// the shades carry the thick drift (wood_cap / stone_cap), the
// paper top itself only holds a thin dusting where it peeks out,
// and the bulb glow dims under it. Same world-space field as
// batches 44-49; snow_amount follows the season, sun_dir /
// sparkle / shade the day cycle in _update_daylight
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.55;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
varying vec3 wpos;
varying vec3 wnormal;
float ls_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float ls_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(ls_hash12(i), ls_hash12(i + vec2(1, 0)), f.x),
			mix(ls_hash12(i + vec2(0, 1)), ls_hash12(i + vec2(1, 1)), f.x), f.y);
}
float ls_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * ls_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / tile_m;
	vec2 uvy = wpos.xz / tile_m;
	vec2 uvz = wpos.xy / tile_m;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	// lift the near-white scan's fibre contrast, warm washi tint
	float lum = dot(alb, vec3(0.35, 0.45, 0.20));
	alb *= tint * (1.0 + (lum - 0.93) * 3.2);
	// long fibre streaks + soft age mottle
	float fibre = texture(macro_tex, vec2((wpos.x + wpos.z) / 0.06,
			wpos.y / 0.55)).r;
	float mottle = texture(macro_tex, wpos.xz / 0.8 + wpos.yy / 1.7).r;
	alb *= mix(0.88, 1.06, fibre) * mix(0.86, 1.04, mottle);
	// face-UV frame shadow: dark where the paper meets the wooden
	// frame, soft inner falloff toward the edges
	vec2 euv = min(UV, 1.0 - UV);
	float edge = min(euv.x, euv.y);
	float frame = 1.0 - smoothstep(0.0, 0.055, edge);
	float inner = smoothstep(0.0, 0.30, edge);
	alb *= (1.0 - frame * 0.55) * mix(0.76, 1.0, inner);
	// grime settling at the bottom edge of each face
	alb *= mix(0.88, 1.0, smoothstep(0.0, 0.22, UV.y));
	float ls_cover = 0.0;
	float ls_top = smoothstep(0.55, 0.90, wnormal.y);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		vec2 sp = wpos.xz;
		float drift = ls_fbm(sp * 0.55);
		float grain = ls_vnoise(sp * 22.0 + 4.7);
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 ls_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n) * 1.16;
		ls_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		ls_alb = mix(ls_alb, shade_tint * 0.58, hollow * 0.45);
		// thin dusting only: the paper is warm from the bulb,
		// so the cover never closes completely
		ls_cover = snow_amount * snow_strength * ls_top * clamp(
				0.55 + smoothstep(0.28, 0.60,
					drift * 0.75 + mottle * 0.35) * 0.40,
				0.0, 1.0);
		alb = mix(alb, ls_alb, ls_cover * 0.94);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 1.15, 0.72, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.45;
	SPECULAR = 0.28;
	// bulb glow through the paper: brightest at face centre, fibre
	// and AO break it up so it never reads as a flat white box
	float centre = 1.0 - clamp(length((UV - 0.5) * vec2(1.15, 0.9))
			* 1.55, 0.0, 1.0);
	vec3 glow_col = mix(vec3(1.0, 0.62, 0.28), vec3(1.0, 0.82, 0.55),
			centre);
	float glow = lit * (0.30 + 0.95 * centre * centre)
			* mix(0.75, 1.1, fibre) * mix(0.8, 1.05, ao)
			* (1.0 - frame * 0.75)
			* (1.0 - ls_cover * 0.72);
	EMISSION = glow_col * glow;
	BACKLIGHT = alb * (0.35 + 0.65 * lit) * (1.0 - ls_cover * 0.6);
	if (ls_cover > 0.001) {
		ROUGHNESS = mix(ROUGHNESS, 0.62, ls_cover);
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = ls_hash12(cell);
		vec3 facet = normalize(vec3(
				ls_hash12(cell + 17.0) - 0.5,
				1.0 + (ls_hash12(cell + 29.0) - 0.5) * 0.6,
				ls_hash12(cell + 43.0) - 0.5));
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * ls_cover
				* exp(-dist * 0.05);
		EMISSION += sparkle_color * glint * 2.4;
	}
}
"##) }
pub fn BULB_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform float lit = 0.0;
varying vec3 wpos;
varying vec3 wnormal;
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / 0.12;
	vec2 uvy = wpos.xz / 0.12;
	vec2 uvz = wpos.xy / 0.12;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	// lift the near-white scan's fibre contrast, warm frosted tint;
	// the unlit bulb keeps a soft cream tone, never blue-white
	float lum = dot(alb, vec3(0.35, 0.45, 0.20));
	alb *= vec3(1.0, 0.93, 0.80) * (1.0 + (lum - 0.93) * 2.6);
	float fibre = texture(macro_tex, vec2((wpos.x + wpos.z) / 0.03,
			wpos.y / 0.25)).r;
	alb *= mix(0.90, 1.05, fibre);
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal) * 0.45);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 0.85, 0.38, 0.85);
	AO = ao;
	AO_LIGHT_AFFECT = 0.35;
	SPECULAR = 0.45;
	// filament glow diffused through the frosting: brightest on the
	// underside facing the platform, fibre/AO mottling on top
	float under = clamp(-wnormal.y * 0.5 + 0.5, 0.0, 1.0);
	vec3 glow_col = mix(vec3(1.0, 0.60, 0.26), vec3(1.0, 0.84, 0.58),
			under);
	float glow = lit * (0.55 + 1.15 * under * under)
			* mix(0.78, 1.08, fibre) * mix(0.82, 1.05, ao);
	EMISSION = glow_col * glow;
	BACKLIGHT = alb * (0.25 + 0.75 * lit);
}
"##) }
pub fn MAP_PANEL_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
// panel placement in world space: map coords come from wpos, not
// face UVs (BoxMesh UV layout is not a plain 0..1 per face)
uniform vec3 panel_center = vec3(11.3, 4.82, 8.38);
uniform vec2 panel_size = vec2(1.3, 1.55);
varying vec3 wpos;
varying vec3 wnormal;
float hash21(vec2 p) {
	p = fract(p * vec2(234.34, 435.345));
	p += dot(p, p + 34.23);
	return fract(p.x * p.y);
}
float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), f.x),
			mix(hash21(i + vec2(0.0, 1.0)),
					hash21(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int i = 0; i < 5; i++) {
		v += a * vnoise(p);
		p = p * 2.13 + vec2(17.3, 9.1);
		a *= 0.52;
	}
	return v;
}
vec2 seg_d(vec2 p, vec2 a, vec2 b) {
	vec2 pa = p - a;
	vec2 ba = b - a;
	float t = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
	return vec2(length(pa - ba * t), t * length(ba));
}
float box_d(vec2 p, vec2 c, vec2 half_sz) {
	vec2 q = abs(p - c) - half_sz;
	return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0);
}
float line_mask(float d, float w) {
	return 1.0 - smoothstep(w * 0.55, w, d);
}
vec3 pin(vec3 alb, vec2 p, vec2 c, vec3 col) {
	// drop shadow, teardrop body, white core, specular dot
	vec2 tip = c + vec2(0.0, -0.052);
	float d_sh = seg_d(p, c + vec2(0.007, -0.010),
			tip + vec2(0.007, -0.010)).x;
	alb *= 1.0 - line_mask(d_sh, 0.030) * 0.28;
	float d_head = length(p - c);
	float d_tail = seg_d(p, c + vec2(0.0, -0.012), tip).x;
	float body = max(line_mask(d_head, 0.027),
			line_mask(d_tail, 0.016)
					* smoothstep(-0.052, -0.010, p.y - c.y));
	alb = mix(alb, col * 0.72, line_mask(d_head, 0.030) * 0.9);
	alb = mix(alb, col, body);
	alb = mix(alb, vec3(0.97, 0.95, 0.90),
			line_mask(d_head, 0.0115));
	alb = mix(alb, vec3(1.0),
			line_mask(length(p - c - vec2(-0.008, 0.009)), 0.005)
					* 0.85);
	return alb;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	// screen-right is -X on the platform-facing side
	vec2 m = vec2(0.5 - (wpos.x - panel_center.x) / panel_size.x,
			0.5 + (wpos.y - panel_center.y) / panel_size.y);
	vec2 fuv = m * vec2(3.0, 3.6);
	vec3 paper = texture(albedo_tex, fuv).rgb;
	float ao = texture(ao_tex, fuv).r;
	float rough = texture(roughness_tex, fuv).r;
	float lum = dot(paper, vec3(0.35, 0.45, 0.20));
	// parchment: warm cream, fibre contrast lifted like the shades
	vec3 alb = vec3(0.92, 0.83, 0.63)
			* (1.0 + (lum - 0.93) * 2.6);
	float mottle = texture(macro_tex, m * 1.7 + vec2(0.31, 0.57)).r;
	float stain = texture(macro_tex, m * 0.9 + vec2(0.73, 0.12)).r;
	alb *= mix(0.90, 1.04, mottle);
	alb = mix(alb, vec3(0.78, 0.64, 0.42),
			smoothstep(0.62, 0.92, stain) * 0.38);
	if (wnormal.z < -0.5) {
		// p is aspect-corrected so circles stay round
		vec2 p = vec2(m.x * 0.839, m.y);
		vec3 ink = vec3(0.30, 0.22, 0.14);
		// terrain: hypsometric tint rising to the top-right
		float h = clamp(fbm(p * vec2(4.4, 3.6) + vec2(3.7, 1.2))
				* 0.92 + m.y * 0.30 + m.x * 0.14 - 0.34, 0.0, 1.0);
		vec3 terr = mix(vec3(0.62, 0.72, 0.48),
				vec3(0.86, 0.76, 0.52), smoothstep(0.15, 0.45, h));
		terr = mix(terr, vec3(0.76, 0.56, 0.36),
				smoothstep(0.45, 0.72, h));
		terr = mix(terr, vec3(0.58, 0.42, 0.30),
				smoothstep(0.72, 0.95, h));
		alb = mix(alb, terr * (0.90 + 0.16 * mottle), 0.80);
		// contour lines, every third one heavier
		float cf = fract(h * 9.0);
		float cw = fwidth(h * 9.0) * 1.1 + 0.012;
		float contour = 1.0 - smoothstep(0.0, cw, min(cf, 1.0 - cf));
		float cf3 = fract(h * 3.0);
		float index_c = 1.0 - smoothstep(0.0, cw * 1.4,
				min(cf3, 1.0 - cf3));
		alb = mix(alb, vec3(0.55, 0.40, 0.26),
				contour * 0.42 + index_c * 0.36);
		// faint graticule
		vec2 grid = abs(fract(m * vec2(8.0, 10.0)) - 0.5);
		float grat = 1.0 - smoothstep(0.46, 0.5,
				max(grid.x, grid.y));
		alb = mix(alb, vec3(0.45, 0.52, 0.55), grat * 0.16);
		// forest marks: jittered dots where the ground is mid-height
		vec2 cell = floor(m * vec2(30.0, 36.0));
		vec2 jitter = vec2(hash21(cell + 4.7), hash21(cell + 9.3));
		vec2 cpos = (cell + 0.25 + jitter * 0.5) / vec2(30.0, 36.0);
		float tree = line_mask(length(p - vec2(cpos.x * 0.839, cpos.y)),
				0.0095)
				* step(0.68, hash21(cell + 1.9))
				* smoothstep(0.10, 0.28, h)
				* (1.0 - smoothstep(0.62, 0.85, h));
		alb = mix(alb, vec3(0.30, 0.45, 0.28), tree * 0.34);
		// river winding down the right side to the falls pin
		float river_x = (0.80 + 0.055 * sin(m.y * 10.5 + 1.2)
				+ 0.03 * sin(m.y * 23.0)) * 0.839;
		float river_d = abs(p.x - river_x);
		alb = mix(alb, vec3(0.34, 0.55, 0.66),
				line_mask(river_d, 0.013) * 0.9);
		alb = mix(alb, vec3(0.55, 0.72, 0.80),
				line_mask(river_d, 0.0055) * 0.85);
		// coaster loop outline around the start pin
		vec2 loop_c = vec2(0.36 * 0.839, 0.30);
		vec2 loop_r = vec2(0.21 * 0.839, 0.125);
		float loop_d = abs(length((p - loop_c) / loop_r) - 1.0)
				* loop_r.y;
		alb = mix(alb, vec3(0.32, 0.34, 0.40),
				line_mask(loop_d, 0.0042) * 0.68);
		// dashed expedition route, start pin to the ruins pin
		vec2 r0 = vec2(0.30 * 0.839, 0.18);
		vec2 r1 = vec2(0.44 * 0.839, 0.31);
		vec2 r2 = vec2(0.35 * 0.839, 0.45);
		vec2 r3 = vec2(0.53 * 0.839, 0.56);
		vec2 r4 = vec2(0.65 * 0.839, 0.61);
		vec2 r5 = vec2(0.67 * 0.839, 0.70);
		vec2 s0 = seg_d(p, r0, r1);
		vec2 s1 = seg_d(p, r1, r2);
		vec2 s2 = seg_d(p, r2, r3);
		vec2 s3 = seg_d(p, r3, r4);
		vec2 s4 = seg_d(p, r4, r5);
		float route_d = min(min(s0.x, s1.x),
				min(s2.x, min(s3.x, s4.x)));
		float along = s0.y;
		if (s1.x < s0.x) { along = length(r1 - r0) + s1.y; }
		if (s2.x < min(s0.x, s1.x)) {
			along = length(r1 - r0) + length(r2 - r1) + s2.y;
		}
		if (s3.x < min(min(s0.x, s1.x), s2.x)) {
			along = length(r1 - r0) + length(r2 - r1)
					+ length(r3 - r2) + s3.y;
		}
		if (s4.x < min(min(s0.x, s1.x), min(s2.x, s3.x))) {
			along = length(r1 - r0) + length(r2 - r1)
					+ length(r3 - r2) + length(r4 - r3) + s4.y;
		}
		float dash = step(fract(along / 0.052), 0.62);
		alb = mix(alb, vec3(0.98, 0.94, 0.86),
				line_mask(route_d, 0.0095) * dash * 0.9);
		alb = mix(alb, vec3(0.72, 0.24, 0.16),
				line_mask(route_d, 0.0062) * dash);
		// side path to the lookout pin, dotted
		vec2 sp = seg_d(p, r2, vec2(0.24 * 0.839, 0.66));
		float dots = step(fract(sp.y / 0.030), 0.45);
		alb = mix(alb, vec3(0.45, 0.32, 0.20),
				line_mask(sp.x, 0.0048) * dots * 0.9);
		// legend box, bottom-right
		vec2 leg_c = vec2(0.76 * 0.839, 0.115);
		vec2 leg_h = vec2(0.175 * 0.839, 0.082);
		float leg_d = box_d(p, leg_c, leg_h);
		alb = mix(alb, vec3(0.96, 0.91, 0.78),
				(1.0 - smoothstep(-0.002, 0.002, leg_d)) * 0.94);
		alb = mix(alb, ink, line_mask(abs(leg_d), 0.0028) * 0.85);
		for (int i = 0; i < 3; i++) {
			float ry = leg_c.y + 0.042 - float(i) * 0.042;
			vec2 sw = seg_d(p, vec2(leg_c.x - leg_h.x + 0.018, ry),
					vec2(leg_c.x - leg_h.x + 0.058, ry));
			vec3 sw_col = i == 0 ? vec3(0.72, 0.24, 0.16)
					: (i == 1 ? vec3(0.42, 0.62, 0.70)
					: vec3(0.32, 0.34, 0.40));
			float sw_dash = i == 0
					? step(fract(sw.y / 0.016), 0.62) : 1.0;
			alb = mix(alb, sw_col,
					line_mask(sw.x, 0.0042) * sw_dash);
			// caption bars, two weights like set type
			float bar_w = 0.052 + 0.030 * hash21(vec2(float(i), 7.0));
			float bar = 1.0 - smoothstep(-0.001, 0.001,
					box_d(p, vec2(leg_c.x - leg_h.x + 0.070
							+ bar_w * 0.5, ry + 0.006),
							vec2(bar_w * 0.5, 0.0055)));
			float bar2 = 1.0 - smoothstep(-0.001, 0.001,
					box_d(p, vec2(leg_c.x - leg_h.x + 0.070
							+ bar_w * 0.32, ry - 0.009),
							vec2(bar_w * 0.32, 0.0038)));
			alb = mix(alb, ink * 1.25, max(bar, bar2) * 0.75);
		}
		// compass rose, top-left
		vec2 comp = vec2(0.115 * 0.839, 0.665);
		float comp_d = length(p - comp);
		alb = mix(alb, vec3(0.96, 0.91, 0.78),
				line_mask(comp_d, 0.044) * 0.55);
		alb = mix(alb, ink, line_mask(abs(comp_d - 0.042), 0.0026)
				* 0.8);
		vec2 cd = p - comp;
		float star = max(
				line_mask(abs(cd.x), 0.004)
						* line_mask(abs(cd.y), 0.038),
				line_mask(abs(cd.y), 0.004)
						* line_mask(abs(cd.x), 0.038));
		float diag = line_mask(abs(abs(cd.x) - abs(cd.y)), 0.003)
				* line_mask(comp_d, 0.028);
		alb = mix(alb, ink, max(star, diag * 0.7) * 0.85);
		// north arrow head
		float north = line_mask(seg_d(p, comp + vec2(0.0, 0.016),
				comp + vec2(0.0, 0.048)).x,
				mix(0.010, 0.001, clamp((cd.y - 0.016) / 0.032,
						0.0, 1.0)));
		alb = mix(alb, vec3(0.72, 0.24, 0.16), north);
		// scale bar, bottom-left
		for (int i = 0; i < 4; i++) {
			float sx = 0.085 * 0.839 + float(i) * 0.036;
			float segm = 1.0 - smoothstep(-0.001, 0.001,
					box_d(p, vec2(sx + 0.018, 0.052),
							vec2(0.018, 0.006)));
			alb = mix(alb, i % 2 == 0 ? ink : vec3(0.96, 0.91, 0.78),
					segm * 0.9);
			alb = mix(alb, ink, line_mask(abs(box_d(p,
					vec2(sx + 0.018, 0.052), vec2(0.018, 0.006))),
					0.0016) * 0.8);
		}
		// pins: you-are-here, lookout, falls, ruins
		alb = pin(alb, p, vec2(0.24 * 0.839, 0.66),
				vec3(0.16, 0.48, 0.52));
		alb = pin(alb, p, vec2(0.80 * 0.839, 0.42),
				vec3(0.20, 0.45, 0.72));
		alb = pin(alb, p, vec2(0.67 * 0.839, 0.70),
				vec3(0.85, 0.62, 0.16));
		alb = pin(alb, p, vec2(0.30 * 0.839, 0.18),
				vec3(0.80, 0.22, 0.16));
		// double-rule border with corner dots
		vec2 bc = vec2(0.5 * 0.839, 0.5);
		float b1 = box_d(p, bc, vec2(0.452 * 0.839, 0.462));
		float b2 = box_d(p, bc, vec2(0.432 * 0.839, 0.442));
		alb = mix(alb, ink, line_mask(abs(b1), 0.0032) * 0.9);
		alb = mix(alb, ink, line_mask(abs(b2), 0.0016) * 0.75);
		// coffee ring + diagonal crease + pin holes
		float ring = line_mask(abs(length(p - vec2(0.16 * 0.839, 0.30))
				- 0.052), 0.006);
		alb = mix(alb, vec3(0.58, 0.42, 0.24), ring * 0.30);
		float crease = line_mask(abs((m.x + m.y) - 1.28), 0.004);
		alb *= 1.0 - crease * 0.10;
		alb = mix(alb, ink * 0.7,
				line_mask(length(p - vec2(0.055 * 0.839, 0.725)),
						0.006) * 0.8);
		alb = mix(alb, ink * 0.7,
				line_mask(length(p - vec2(0.945 * 0.839, 0.725)),
						0.006) * 0.8);
		// edge age darkening
		vec2 euv = min(m, 1.0 - m);
		alb *= mix(0.82, 1.0, smoothstep(0.0, 0.09,
				min(euv.x * 0.839, euv.y)));
	} else {
		alb *= 0.88;  // paper stock edge / covered back
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tn = texture(normal_tex, fuv).rgb * 2.0 - 1.0;
	vec3 world_n = normalize(wnormal
			+ vec3(tn.x, tn.y, 0.0) * 0.22
			* step(0.5, abs(wnormal.z)));
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * 1.1, 0.74, 0.98);
	AO = ao;
	AO_LIGHT_AFFECT = 0.4;
	SPECULAR = 0.26;
}
"##) }
pub fn FACADE_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec3 glass_tint : source_color = vec3(0.16, 0.26, 0.36);
uniform vec2 tile_m = vec2(2.2, 2.2);
uniform float normal_strength = 0.8;
uniform float seed_v = 0.0;
uniform float dusk = 0.0;
// distance haze (batch 67): aerial perspective matching the
// ground melt (batch 66) so distant buildings / trees stop
// floating saturated over the hazed ground; warm toward the
// sun's azimuth at sunset, driven from _update_daylight
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 1.0;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);

varying vec3 wpos;
varying vec3 wnormal;
float hash21(vec2 p) {
	p = fract(p * vec2(234.34, 435.345));
	p += dot(p, p + 34.23);
	return fract(p.x * p.y);
}
float box_d(vec2 p, vec2 c, vec2 half_sz) {
	vec2 q = abs(p - c) - half_sz;
	return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0);
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = vec2(wpos.z / tile_m.x, wpos.y / tile_m.y);
	vec2 uvy = vec2(wpos.x / tile_m.x, wpos.z / tile_m.y);
	vec2 uvz = vec2(wpos.x / tile_m.x, wpos.y / tile_m.y);
	vec3 alb = texture(albedo_tex, uvx, 0.7).rgb * blend.x
			+ texture(albedo_tex, uvy, 0.7).rgb * blend.y
			+ texture(albedo_tex, uvz, 0.7).rgb * blend.z;
	float ao = texture(ao_tex, uvx, 0.7).r * blend.x
			+ texture(ao_tex, uvy, 0.7).r * blend.y
			+ texture(ao_tex, uvz, 0.7).r * blend.z;
	float rough = texture(roughness_tex, uvx, 0.7).r * blend.x
			+ texture(roughness_tex, uvy, 0.7).r * blend.y
			+ texture(roughness_tex, uvz, 0.7).r * blend.z;
	alb *= tint;
	// large weather stains + fine grime mottle (world scale)
	float macro = texture(macro_tex, vec2(wpos.x + wpos.z, wpos.y) / 9.0).r;
	float macro2 = texture(macro_tex,
			vec2(wpos.x - wpos.z, wpos.y) / 3.1 + vec2(0.37, 0.71)).r;
	alb *= mix(0.78, 1.06, macro) * mix(0.90, 1.04, macro2);
	// rain streaks running down the wall
	float streak = texture(macro_tex,
			vec2((wpos.x + wpos.z) / 0.55, wpos.y / 7.0)).r;
	alb *= mix(1.0, mix(0.88, 1.0, streak), 1.0 - an.y);
	// ground splash grime
	alb *= mix(0.72, 1.0, smoothstep(0.0, 1.6, wpos.y));
	// roof slab: dark weathered concrete, no windows
	float roof = smoothstep(0.55, 0.9, an.y);
	alb = mix(alb, alb * vec3(0.42, 0.42, 0.44), roof);
	rough = mix(rough, 0.95, roof);
	// ---- window grid on vertical faces (world metres) ----
	float vert = 1.0 - roof;
	vec2 fuv = an.x > an.z ? vec2(wpos.z, wpos.y) : vec2(wpos.x, wpos.y);
	float face_id = an.x > an.z ? sign(wnormal.x) * 3.0
			: sign(wnormal.z) * 7.0;
	vec2 cell_sz = vec2(3.0, 3.3);
	vec2 cell = floor(fuv / cell_sz);
	vec2 lp = fuv - cell * cell_sz;
	// window rect inside the cell: 1.3 x 1.8 m, sill at 0.95 m
	vec2 wc = vec2(1.5, 1.85);
	vec2 wh = vec2(0.65, 0.90);
	float aa = max(fwidth(fuv.x), fwidth(fuv.y)) * 1.2 + 0.004;
	float d_glass = box_d(lp, wc, wh);
	float d_frame = box_d(lp, wc, wh + vec2(0.10));
	float glass_m = (1.0 - smoothstep(-aa, aa, d_glass)) * vert;
	float frame_m = (1.0 - smoothstep(-aa, aa, d_frame)) * vert;
	// floor band shadow line at each storey
	float band = (1.0 - smoothstep(0.0, 0.10, lp.y)) * vert;
	alb *= 1.0 - band * 0.16;
	// grime streak below the sill
	float below = smoothstep(0.95, 0.15, lp.y)
			* smoothstep(0.85, 0.45, abs(lp.x - wc.x)) * vert;
	alb *= 1.0 - below * 0.20 * (0.5 + 0.5 * macro2);
	float h1 = hash21(cell + vec2(face_id + seed_v, seed_v * 1.7));
	float h2 = hash21(cell * 1.31 + vec2(seed_v * 2.3, face_id));
	// frame: dark painted metal/wood, sill lighter on top edge
	vec3 frame_col = vec3(0.13, 0.12, 0.11) * (0.8 + 0.4 * h2);
	alb = mix(alb, frame_col, frame_m);
	rough = mix(rough, 0.55, frame_m);
	// glass: sky reflection gradient + per-window variation
	float grad = clamp((lp.y - (wc.y - wh.y)) / (2.0 * wh.y), 0.0, 1.0);
	vec3 glass = glass_tint * mix(0.55, 1.5, grad);
	glass = mix(glass, vec3(0.55, 0.65, 0.72), h1 * 0.45);
	// some windows have blinds drawn
	float blinds = step(0.78, h2);
	float slat = 0.85 + 0.15 * sin(lp.y * 90.0);
	glass = mix(glass, vec3(0.62, 0.60, 0.54) * slat, blinds * 0.85);
	// recess shading: darker toward the frame edges
	float recess = smoothstep(0.0, -0.16, d_glass);
	glass *= mix(0.55, 1.0, recess);
	alb = mix(alb, glass, glass_m);
	rough = mix(rough, mix(0.08, 0.6, blinds), glass_m);
	// mullion cross bars over the glass
	float mull_v = (1.0 - smoothstep(0.018, 0.018 + aa, abs(lp.x - wc.x)));
	float mull_h = (1.0 - smoothstep(0.018, 0.018 + aa,
			abs(lp.y - (wc.y + 0.25))));
	float mull = max(mull_v, mull_h) * glass_m;
	alb = mix(alb, frame_col, mull);
	rough = mix(rough, 0.55, mull);
	ALBEDO = alb * COLOR.rgb;
	// wall normal from the PBR maps; glass stays flat (recessed)
	vec3 tnx = texture(normal_tex, uvx, 0.7).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy, 0.7).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz, 0.7).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength);
	world_n = mix(world_n, wnormal, glass_m);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough, 0.05, 1.0);
	AO = mix(ao, 0.75, glass_m);
	AO_LIGHT_AFFECT = 0.6;
	SPECULAR = mix(0.28, 0.95, glass_m * (1.0 - blinds));
	// evening: a share of windows light up warm
	float lit = step(h1, 0.30) * (1.0 - blinds * 0.6);
	vec3 lamp = mix(vec3(1.0, 0.62, 0.28), vec3(1.0, 0.80, 0.52), h2);
	EMISSION = lamp * lit * glass_m * dusk * (0.8 + 0.6 * h2);
	// distance haze melt (batch 67, see uniforms)
	float cam_dist = length(wpos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = wpos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		// lit windows dim through the haze like everything else
		EMISSION *= 1.0 - haze_f * 0.55;
		AO = mix(AO, 1.0, haze_f);
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn METAL_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D metalness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float tile_m = 0.9;
uniform float normal_strength = 0.7;
uniform float rough_mul = 1.0;
uniform float metal_mul = 1.0;
uniform float wear_top = 0.0;
uniform float local_space = 0.0;
uniform vec3 emission_color : source_color = vec3(0.0);
// winter snow on painted metal (batch 55, ferris gondola roofs
// + rim): snow_strength 0 for every other metal part. The
// pattern is glued in LOCAL (model) space -- mode 1 caps the
// local +Y face (gondola roof slab), mode 2 caps the outward
// radial surface of the rim torus -- so the snow rotates with
// the wheel instead of swimming through it. snow_plane picks
// the torus ring plane: 0 = XZ (mesh-local, desktop), 1 = XY
// (merged Web geometry bakes wheel-space positions). Batch 63
// adds mode 3 for the winch-drum flange discs: a patchy cap on
// the rim top edge (plus a thin dusting caught on the upper
// face edge), glued in model space so it turns with the drum
// (snow_plane 0 = cylinder-local -Z up before merging, 1 =
// drum-space Y up once merged; snow_seed keeps the two
// flanges from wearing identical frost). Batch 64 adds mode 4
// for the platform-corner pulley and lift-base sprocket
// torus rims: a patchy cap glued to the top arc of the rim
// in model space (snow_plane 0 = torus-local -Z up before
// merging, 1 = baked XY ring around snow_center once
// merged), turning with the wheel. Sun / sparkle / shade
// follow the day cycle in _update_daylight via
// _slope_snow_mats; snow_amount follows the season.
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.0;
uniform float snow_mode = 0.0;
uniform float snow_plane = 0.0;
uniform vec2 snow_seed = vec2(0.0);
uniform vec3 snow_center = vec3(0.0);
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
// distance haze (batch 68): aerial perspective matching the
// ground / facades / leaves (batches 66-67), warm toward the
// sunset azimuth. haze_strength 0 = untouched, so near paint /
// metal (cars, panel, motor) never washes out; only far
// skyline + attraction materials opt in via _haze_opt_in.
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 0.0;
varying vec3 wpos;
varying vec3 wnormal;
varying vec3 lnormal;
varying vec3 lpos;
varying vec3 world_pos;
varying vec3 snow_wdir;
float mt_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float mt_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mt_hash12(i), mt_hash12(i + vec2(1, 0)), f.x),
			mix(mt_hash12(i + vec2(0, 1)), mt_hash12(i + vec2(1, 1)), f.x), f.y);
}
float mt_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * mt_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float mt_snow_height(vec2 p) {
	return mt_fbm(p * 0.55) * 0.75 + mt_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	// local_space=1 projects in model space so rotating parts
	// (ferris wheel) carry their paint instead of swimming
	// through a world-space texture
	wpos = mix((MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz, VERTEX, local_space);
	// merged (Web) geometry bakes world positions into VERTEX, so
	// local-space parts far from the origin get huge UVs and the
	// texture collapses to mip patches; wrapping by a whole number
	// of tiles keeps the sampled pattern identical
	wpos.xz = mod(wpos.xz, vec2(tile_m * 16.0));
	wnormal = normalize(mix(
			(MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz, NORMAL, local_space));
	lnormal = NORMAL;
	lpos = VERTEX;
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	// local direction the snow cap faces (roof top / rim outward
	// / drum-flange top edge)
	vec3 cap_dir = vec3(0.0, 1.0, 0.0);
	if (snow_mode > 2.5) {
		cap_dir = snow_plane > 0.5
				? vec3(0.0, 1.0, 0.0) : vec3(0.0, 0.0, -1.0);
	} else if (snow_mode > 1.5) {
		cap_dir = snow_plane > 0.5
				? normalize(vec3(VERTEX.x, VERTEX.y, 0.0) + vec3(0.0001))
				: normalize(vec3(VERTEX.x, 0.0, VERTEX.z) + vec3(0.0001));
	}
	snow_wdir = normalize((MODEL_MATRIX * vec4(cap_dir, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / tile_m;
	vec2 uvy = wpos.xz / tile_m;
	vec2 uvz = wpos.xy / tile_m;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	float metal = texture(metalness_tex, uvx).r * blend.x
			+ texture(metalness_tex, uvy).r * blend.y
			+ texture(metalness_tex, uvz).r * blend.z;
	alb *= tint;
	float macro = texture(macro_tex, wpos.xz / 5.0 + wpos.yy / 7.0).r;
	alb *= mix(0.86, 1.08, macro);
	// grime low on the part, near the ground line
	alb *= mix(0.78, 1.0, smoothstep(0.0, 0.7, wpos.y));
	rough = clamp(rough * rough_mul, 0.08, 1.0);
	metal = clamp(metal * metal_mul, 0.0, 1.0);
	// wheel-polished running band on the rail head
	float wear = wear_top * smoothstep(0.72, 0.96, lnormal.y);
	alb = mix(alb, vec3(0.82, 0.84, 0.86), wear * 0.85);
	rough = mix(rough, 0.16, wear);
	metal = mix(metal, 1.0, wear);
	// winter snow cap glued in local space (batch 55): the
	// drift field is sampled from model coordinates, so it
	// rotates with the wheel; only the cap direction (roof
	// top face / rim outward surface) takes the snow
	float mt_cover = 0.0;
	float mt_crust = 0.0;
	float mt_top = 0.0;
	vec2 mt_sp = lpos.xz;
	vec3 mt_dn = snow_wdir;
	float mt_macro = macro;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		vec3 mt_up = vec3(0.0, 1.0, 0.0);
		vec3 mt_tan = vec3(1.0, 0.0, 0.0);
		vec3 mt_bit = vec3(0.0, 0.0, 1.0);
		if (snow_mode > 3.5) {
			// pulley / sprocket torus: patchy cap glued to
			// the top arc of the rim in model space, turning
			// with the wheel; desktop torus ring is XZ
			// (local -Z up), merged bakes the wheel into the
			// XY plane around snow_center (Y up)
			mt_up = snow_plane > 0.5
					? vec3(0.0, 1.0, 0.0) : vec3(0.0, 0.0, -1.0);
			mt_bit = snow_plane > 0.5
					? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0);
			vec3 cpos = lpos - (snow_plane > 0.5
					? snow_center : vec3(0.0));
			vec2 ring_pos = vec2(dot(cpos, mt_tan),
					dot(cpos, mt_up));
			float mt_r = length(ring_pos);
			float mt_ang = mt_r > 0.001
					? ring_pos.y / mt_r : 0.0;
			float rim_top = smoothstep(0.30, 0.80,
					dot(normalize(lnormal), mt_up))
					* smoothstep(0.25, 0.75, mt_ang);
			float face_edge = smoothstep(0.70, 0.95,
					abs(dot(normalize(lnormal), mt_bit)))
					* smoothstep(0.55, 0.92, mt_ang) * 0.45;
			mt_top = max(rim_top, face_edge);
			mt_sp = vec2(dot(cpos, mt_tan),
					dot(cpos, mt_bit)) * 3.2 + snow_seed;
			mt_macro = texture(macro_tex, mt_sp * 0.37).r;
		} else if (snow_mode > 2.5) {
			// drum flange: snow glued to the rim top edge in
			// model space, turning with the drum; the disc
			// faces stay bare apart from a thin dusting
			// caught on the upper face edge
			mt_up = snow_plane > 0.5
					? vec3(0.0, 1.0, 0.0) : vec3(0.0, 0.0, -1.0);
			mt_bit = snow_plane > 0.5
					? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0);
			vec3 mt_axis = snow_plane > 0.5
					? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0);
			vec2 radial_pos = vec2(dot(lpos, mt_tan),
					dot(lpos, mt_up));
			float mt_r = length(radial_pos);
			float mt_ang = mt_r > 0.001
					? radial_pos.y / mt_r : 0.0;
			float rim_top = smoothstep(0.30, 0.80,
					dot(normalize(lnormal), mt_up));
			float face_edge = smoothstep(0.75, 0.95,
					abs(dot(normalize(lnormal), mt_axis)))
					* smoothstep(0.235, 0.325, mt_r)
					* smoothstep(0.42, 0.85, mt_ang) * 0.55;
			mt_top = max(rim_top, face_edge);
			mt_sp = vec2(dot(lpos, mt_tan),
					dot(lpos, mt_bit)) * 3.2 + snow_seed;
			mt_macro = texture(macro_tex, mt_sp * 0.37).r;
		} else if (snow_mode > 1.5) {
			vec3 radial = snow_plane > 0.5
					? normalize(vec3(lpos.x, lpos.y, 0.0) + vec3(0.0001))
					: normalize(vec3(lpos.x, 0.0, lpos.z) + vec3(0.0001));
			mt_top = smoothstep(0.05, 0.65,
					dot(normalize(lnormal), radial));
			mt_sp = snow_plane > 0.5 ? lpos.xy : lpos.xz;
		} else {
			mt_top = smoothstep(0.35, 0.75, lnormal.y);
		}
		float drift = mt_fbm(mt_sp * 0.55);
		float grain = mt_vnoise(mt_sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = mt_snow_height(mt_sp);
		float hx = mt_snow_height(mt_sp + vec2(e, 0.0));
		float hz = mt_snow_height(mt_sp + vec2(0.0, e));
		if (snow_mode > 2.5) {
			// snow normal in the flange frame, so it rides
			// around with the drum instead of staying world-up
			vec3 mt_dn_raw = normalize(vec3(
					-(hx - h0) / e * 0.30, 1.0,
					-(hz - h0) / e * 0.30));
			mt_dn = normalize((MODEL_MATRIX * vec4(
					mt_tan * mt_dn_raw.x + mt_up * mt_dn_raw.y
					+ mt_bit * mt_dn_raw.z, 0.0)).xyz);
		} else {
			mt_dn = normalize(snow_wdir + vec3(
					-(hx - h0) / e * 0.30, 0.0,
					-(hz - h0) / e * 0.30));
		}
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 mt_alb = mix(vec3(0.29, 0.37, 0.52),
				vec3(0.47, 0.52, 0.60), drift_n)
				* (snow_mode > 2.5 ? 1.28 : 1.08);
		mt_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		mt_alb = mix(mt_alb, shade_tint * 0.55, hollow * 0.65);
		mt_crust = smoothstep(0.58, 0.82, mt_fbm(mt_sp * 0.9 + 31.0));
		float joint_snow = smoothstep(0.78, 0.38, ao) * 0.30;
		// the turning drum sheds most snow off the flange
		// edge, leaving a patchier cap than the ferris roofs
		float board = snow_mode > 2.5
				? 0.44 + smoothstep(0.30, 0.62,
						drift * 0.75 + mt_macro * 0.35) * 0.50
				: 0.65 + smoothstep(0.30, 0.58,
						drift * 0.80 + mt_macro * 0.30) * 0.35;
		mt_cover = snow_amount * snow_strength * mt_top * clamp(
				board + joint_snow * (0.45 + 0.55 * drift_n),
				0.0, 1.0);
		// bare paint where the snow wore off reads frozen-damp
		alb = mix(alb, alb * vec3(0.72, 0.76, 0.88),
				snow_amount * mt_top * (1.0 - mt_cover) * 0.50);
		alb = mix(alb, mt_alb, mt_cover * 0.92);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength * (1.0 - wear * 0.8));
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = rough;
	METALLIC = metal;
	AO = ao;
	AO_LIGHT_AFFECT = 0.5;
	SPECULAR = 0.6;
	EMISSION = emission_color;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wore off the paint
		float damp = mt_top * (1.0 - mt_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.50);
		SPECULAR = mix(SPECULAR, 0.60, damp * 0.55);
		METALLIC = mix(METALLIC, 0.0, mt_cover);
	}
	if (mt_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * mt_dn),
				mt_cover * mt_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, mt_crust),
				mt_cover);
		SPECULAR = mix(SPECULAR, 0.42, mt_cover);
		BACKLIGHT = shade_tint * 0.14 * mt_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - world_pos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(mt_sp * 55.0);
		float hc = mt_hash12(cell);
		vec3 facet = normalize(mt_dn + vec3(
				mt_hash12(cell + 17.0) - 0.5,
				mt_hash12(cell + 29.0) - 0.5,
				mt_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * mt_cover
				* exp(-dist * 0.05);
		EMISSION = emission_color + sparkle_color * glint * 2.4;
	}
	// distance haze melt (batch 68, see uniforms)
	float cam_dist = length(world_pos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = world_pos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		AO = mix(AO, 1.0, haze_f);
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		METALLIC = mix(METALLIC, 0.0, haze_f);
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn PAINT_GENTLE_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D paint_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D paint_ao : repeat_enable, filter_linear_mipmap;
uniform sampler2D paint_rough : repeat_enable, filter_linear_mipmap;
uniform sampler2D paint_normal : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform float rough_base = 0.38;
uniform float seed_v = 0.0;
uniform float local_space = 0.0;
uniform float grime_lift = 0.0;
uniform float grime_y0 = 0.0;
uniform float oil_amount = 0.0;
uniform float tile_scale = 1.1;
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.0;
uniform float snow_cover_floor = 0.65;
uniform float snow_local = 0.0;
uniform vec2 snow_seed = vec2(0.0);
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
// distance haze (batch 68): aerial perspective matching the
// ground / facades / leaves (batches 66-67), warm toward the
// sunset azimuth. haze_strength 0 = untouched, so near paint /
// metal (cars, panel, motor) never washes out; only far
// skyline + attraction materials opt in via _haze_opt_in.
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 0.0;
varying vec3 ppos;
varying vec3 pnormal;
varying vec3 wnormal;
varying vec3 world_pos;
varying mat3 prot;
float pg_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float pg_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(pg_hash12(i), pg_hash12(i + vec2(1, 0)), f.x),
			mix(pg_hash12(i + vec2(0, 1)), pg_hash12(i + vec2(1, 1)), f.x), f.y);
}
float pg_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * pg_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float pg_snow_height(vec2 p) {
	return pg_fbm(p * 0.55) * 0.75 + pg_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	// local_space=1 projects in model space so moving parts (car
	// body paint, lap-bar pads) carry their wear instead of
	// swimming through a world-space texture; lighting still uses
	// the true world normal
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	world_pos = wp;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	if (local_space > 0.5) {
		ppos = VERTEX;
		pnormal = NORMAL;
		prot = mat3(MODEL_MATRIX);
	} else {
		ppos = wp;
		pnormal = wnormal;
		prot = mat3(1.0);
	}
}
void fragment() {
	vec3 an = abs(pnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = ppos.zy / tile_scale + seed_v;
	vec2 uvy = ppos.xz / tile_scale + seed_v;
	vec2 uvz = ppos.xy / tile_scale + seed_v;
	float lum = texture(paint_tex, uvx).r * blend.x
		+ texture(paint_tex, uvy).r * blend.y
		+ texture(paint_tex, uvz).r * blend.z;
	float ao = texture(paint_ao, uvx).r * blend.x
		+ texture(paint_ao, uvy).r * blend.y
		+ texture(paint_ao, uvz).r * blend.z;
	float rough_tex = texture(paint_rough, uvx).r * blend.x
		+ texture(paint_rough, uvy).r * blend.y
		+ texture(paint_rough, uvz).r * blend.z;
	float macro = texture(macro_tex, ppos.xz / 3.1 + ppos.yy / 4.7
		+ seed_v).r;
	// intact paint: colour stays vivid, only a whisper of mottle
	vec3 paint = tint * mix(0.85, 1.0, lum) * mix(0.94, 1.03, macro);
	paint *= mix(0.92, 1.0, ao);
	// sparse small chips to grey primer, never a ruined surface
	float chip = smoothstep(0.58, 0.76, lum)
		* smoothstep(0.45, 0.72, macro);
	chip = clamp(chip * 1.25, 0.0, 0.55);
	vec3 primer = vec3(0.42, 0.40, 0.38) * mix(0.8, 1.05, ao);
	// grime settling low on the part (grime_y0 lifts the band
	// to parts mounted above ground level, e.g. the lift motor)
	float low_band = smoothstep(grime_y0, grime_y0 + 0.55,
		ppos.y + grime_lift);
	paint *= mix(0.88, 1.0, low_band);
	vec3 alb = mix(paint, primer, chip);
	// machine oil: dark glossy streaks running down from the
	// bearings, pooling low on the casing (oil_amount > 0 only
	// for machinery paint; other props stay clean)
	float oil_noise = texture(macro_tex,
		vec2((ppos.x + ppos.z) * 1.9, ppos.y * 0.22) + seed_v).r;
	float oil = oil_amount * (smoothstep(0.42, 0.72, oil_noise)
		* mix(1.0, 0.30, low_band)
		+ 0.38 * (1.0 - low_band)
		* smoothstep(0.35, 0.65, oil_noise));
	alb = mix(alb, vec3(0.045, 0.038, 0.030), clamp(oil, 0.0, 0.85));
	// winter snow cap on upward faces (batches 56, 59): drift
	// field shared with the ground snow, lodged in the paint AO
	// recesses; bare paint reads frozen-damp. Static parts
	// sample it in world space; the moving lap-bar pad
	// (snow_local > 0) samples it in model space so the pattern
	// rides with the bar instead of swimming.
	float pg_cover = 0.0;
	float pg_crust = 0.0;
	float pg_top = 0.0;
	vec3 pg_up = snow_local > 1.5 ? vec3(1.0, 0.0, 0.0)
			: vec3(0.0, 1.0, 0.0);
	vec3 pg_tan = snow_local > 1.5 ? vec3(0.0, 1.0, 0.0)
			: vec3(1.0, 0.0, 0.0);
	vec3 pg_bit = vec3(0.0, 0.0, 1.0);
	vec2 pg_sp = snow_local > 0.5
			? vec2(dot(ppos, pg_tan), dot(ppos, pg_bit)) * 2.6
					+ snow_seed
			: world_pos.xz;
	vec3 pg_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		pg_top = smoothstep(0.35, 0.75, snow_local > 0.5
				? dot(pnormal, pg_up) : wnormal.y);
		float drift = pg_fbm(pg_sp * 0.55);
		float grain = pg_vnoise(pg_sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = pg_snow_height(pg_sp);
		float hx = pg_snow_height(pg_sp + vec2(e, 0.0));
		float hz = pg_snow_height(pg_sp + vec2(0.0, e));
		vec3 pg_dn_raw = normalize(vec3(
				-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		pg_dn = snow_local > 0.5
				? normalize(prot * (pg_tan * pg_dn_raw.x
						+ pg_up * pg_dn_raw.y
						+ pg_bit * pg_dn_raw.z))
				: pg_dn_raw;
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 pg_alb = mix(vec3(0.29, 0.37, 0.52),
				vec3(0.47, 0.52, 0.60), drift_n) * 1.08;
		pg_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		pg_alb = mix(pg_alb, shade_tint * 0.55, hollow * 0.65);
		pg_crust = smoothstep(0.58, 0.82, pg_fbm(pg_sp * 0.9 + 31.0));
		float joint_snow = smoothstep(0.78, 0.38, ao) * 0.30;
		float board = snow_cover_floor + smoothstep(0.30, 0.58,
				drift * 0.80 + macro * 0.30)
				* (1.0 - snow_cover_floor);
		pg_cover = snow_amount * snow_strength * pg_top * clamp(
				board + joint_snow * (0.45 + 0.55 * drift_n),
				0.0, 1.0);
		alb = mix(alb, alb * vec3(0.72, 0.76, 0.88),
				snow_amount * pg_top * (1.0 - pg_cover) * 0.50);
		alb = mix(alb, pg_alb, pg_cover * 0.92);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(paint_normal, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(paint_normal, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(paint_normal, uvz).rgb * 2.0 - 1.0;
	float sx = sign(pnormal.x + 0.0001);
	float sy = sign(pnormal.y + 0.0001);
	float sz = sign(pnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
		+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
		+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal
		+ (normalize(prot * wn) - wnormal) * 0.32);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(mix(mix(rough_base + (rough_tex - 0.6) * 0.35,
		0.85, chip), 0.20, clamp(oil, 0.0, 0.8)), 0.18, 0.9);
	METALLIC = mix(0.05, 0.35, chip);
	AO = mix(ao, 1.0, 0.45);
	AO_LIGHT_AFFECT = 0.45;
	SPECULAR = mix(0.55, 0.85, clamp(oil, 0.0, 0.8));
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wore off the paint
		float damp = pg_top * (1.0 - pg_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.50);
		SPECULAR = mix(SPECULAR, 0.60, damp * 0.55);
		METALLIC = mix(METALLIC, 0.0, pg_cover);
	}
	if (pg_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * pg_dn),
				pg_cover * pg_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, pg_crust),
				pg_cover);
		SPECULAR = mix(SPECULAR, 0.42, pg_cover);
		BACKLIGHT = shade_tint * 0.14 * pg_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - world_pos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(pg_sp * 55.0);
		float hc = pg_hash12(cell);
		vec3 facet = normalize(pg_dn + vec3(
				pg_hash12(cell + 17.0) - 0.5,
				pg_hash12(cell + 29.0) - 0.5,
				pg_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * pg_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
	// distance haze melt (batch 68, see uniforms)
	float cam_dist = length(world_pos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = world_pos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		AO = mix(AO, 1.0, haze_f);
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		METALLIC = mix(METALLIC, 0.0, haze_f);
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn CANOPY_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D paint_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D paint_ao : repeat_enable, filter_linear_mipmap;
uniform sampler2D paint_rough : repeat_enable, filter_linear_mipmap;
uniform sampler2D paint_normal : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec2 center = vec2(0.0);
uniform vec3 red_col : source_color = vec3(0.52, 0.13, 0.11);
uniform vec3 cream_col : source_color = vec3(0.88, 0.81, 0.68);
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.95;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
// distance haze (batch 69): aerial perspective matching the
// ground / facades / leaves / skyline (batches 66-68), warm
// toward the sunset azimuth. haze_strength 0 = untouched, so
// near parts never wash out; only distant-attraction materials
// opt in via _haze_opt_in.
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 0.0;
varying vec3 wpos;
varying vec3 wnormal;
float cn_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float cn_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(cn_hash12(i), cn_hash12(i + vec2(1, 0)), f.x),
			mix(cn_hash12(i + vec2(0, 1)), cn_hash12(i + vec2(1, 1)), f.x), f.y);
}
float cn_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * cn_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float cn_snow_height(vec2 p) {
	return cn_fbm(p * 0.55) * 0.75 + cn_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = wpos.zy / 1.4 + 0.37;
	vec2 uvy = wpos.xz / 1.4 + 0.37;
	vec2 uvz = wpos.xy / 1.4 + 0.37;
	float lum = texture(paint_tex, uvx).r * blend.x
		+ texture(paint_tex, uvy).r * blend.y
		+ texture(paint_tex, uvz).r * blend.z;
	float ao = texture(paint_ao, uvx).r * blend.x
		+ texture(paint_ao, uvy).r * blend.y
		+ texture(paint_ao, uvz).r * blend.z;
	float rough_tex = texture(paint_rough, uvx).r * blend.x
		+ texture(paint_rough, uvy).r * blend.y
		+ texture(paint_rough, uvz).r * blend.z;
	float macro = texture(macro_tex, wpos.xz / 3.4 + wpos.yy / 5.1).r;
	// radial panels: 10 red + 10 cream stripes around the cone
	vec2 d = wpos.xz - center;
	float radius = length(d);
	float ang = atan(d.y, d.x);
	float seg = ang / 6.2831853 * 10.0;
	float f = fract(seg);
	float fw = fwidth(seg) + 0.001;
	float stripe = smoothstep(0.5 - fw, 0.5 + fw, f)
		- smoothstep(1.0 - fw, 1.0, f);
	// each panel bellies slightly between its ribs
	float phase = fract(seg * 2.0);
	float sag = 0.90 + 0.10 * sin(phase * 3.14159265);
	vec3 base = mix(red_col, cream_col, stripe);
	// underside reads as muted lining, not bright stripes
	base = mix(base, cream_col * 0.88,
		smoothstep(-0.25, -0.75, wnormal.y) * 0.6);
	vec3 paint = base * mix(0.82, 1.02, lum)
		* mix(0.90, 1.04, macro) * sag;
	paint *= mix(0.92, 1.0, ao);
	// rain streaks running down the slope, grime at the eave
	float streak = texture(macro_tex,
		vec2(ang * 3.5, radius * 0.10)).r;
	paint *= mix(1.0, mix(0.82, 1.0, streak),
		smoothstep(1.5, 4.0, radius));
	paint *= 1.0 - smoothstep(5.8, 7.4, radius) * 0.16;
	float chip = smoothstep(0.58, 0.76, lum)
		* smoothstep(0.45, 0.72, macro);
	chip = clamp(chip * 1.1, 0.0, 0.42);
	vec3 primer = vec3(0.42, 0.40, 0.38) * mix(0.8, 1.05, ao);
	vec3 alb = mix(paint, primer, chip);
	// winter snow blanket on the cone (batch 53)
	float cn_cover = 0.0;
	float cn_crust = 0.0;
	float cn_top = smoothstep(0.35, 0.75, wnormal.y);
	vec3 cn_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		vec2 sp = wpos.xz;
		float drift = cn_fbm(sp * 0.55);
		float grain = cn_vnoise(sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = cn_snow_height(sp);
		float hx = cn_snow_height(sp + vec2(e, 0.0));
		float hz = cn_snow_height(sp + vec2(0.0, e));
		cn_dn = normalize(vec3(-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 cn_alb = mix(vec3(0.34, 0.41, 0.55),
				vec3(0.52, 0.56, 0.62), drift_n) * 1.08;
		cn_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		cn_alb = mix(cn_alb, shade_tint * 0.58, hollow * 0.55);
		cn_crust = smoothstep(0.58, 0.82, cn_fbm(sp * 0.9 + 31.0));
		// 20-degree cone: holds well at the apex, sheds
		// toward the eave; snow lodges in the panel
		// valleys between ribs and the paint AO
		float hold = mix(0.75, 1.0, smoothstep(0.80, 0.99, wnormal.y));
		float apex = mix(0.55, 1.0, smoothstep(7.4, 1.2, radius));
		float valley = (1.0 - sin(phase * 3.14159265)) * 0.16;
		float joint_snow = valley
				+ smoothstep(0.78, 0.38, ao) * 0.30;
		float slide = smoothstep(0.62, 0.85, streak)
				* (1.0 - hold) * 0.55
				* smoothstep(1.5, 4.0, radius);
		float board = 0.55 + smoothstep(0.30, 0.58,
				drift * 0.80 + macro * 0.30) * 0.45;
		cn_cover = snow_amount * snow_strength * cn_top * clamp(
				board * hold * apex
				+ joint_snow * (0.45 + 0.55 * drift_n)
				- slide, 0.0, 1.0);
		// bare paint where the snow wore off reads frozen-damp
		alb = mix(alb, alb * vec3(0.72, 0.76, 0.88),
				snow_amount * cn_top * (1.0 - cn_cover) * 0.50);
		alb = mix(alb, cn_alb, cn_cover * 0.92);
	}
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(paint_normal, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(paint_normal, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(paint_normal, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
		+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
		+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal) * 0.30);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(mix(0.56 + (rough_tex - 0.6) * 0.30,
		0.85, chip), 0.30, 0.9);
	METALLIC = mix(0.02, 0.30, chip);
	AO = mix(ao, 1.0, 0.45);
	AO_LIGHT_AFFECT = 0.45;
	SPECULAR = 0.45;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wore off the paint
		float damp = cn_top * (1.0 - cn_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.50);
		SPECULAR = mix(SPECULAR, 0.60, damp * 0.55);
		METALLIC = mix(METALLIC, 0.0, cn_cover);
	}
	if (cn_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * cn_dn),
				cn_cover * cn_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, cn_crust),
				cn_cover);
		SPECULAR = mix(SPECULAR, 0.42, cn_cover);
		BACKLIGHT = shade_tint * 0.14 * cn_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - wpos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(wpos.xz * 55.0);
		float hc = cn_hash12(cell);
		vec3 facet = normalize(cn_dn + vec3(
				cn_hash12(cell + 17.0) - 0.5,
				cn_hash12(cell + 29.0) - 0.5,
				cn_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * cn_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
	// distance haze melt (batch 69, see uniforms)
	float cam_dist = length(wpos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = wpos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		AO = mix(AO, 1.0, haze_f);
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		METALLIC = mix(METALLIC, 0.0, haze_f);
		BACKLIGHT *= 1.0 - haze_f;
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn PAINTED_WOOD_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D wood_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D wood_normal : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D wood_rough : repeat_enable, filter_linear_mipmap;
uniform sampler2D wood_ao : repeat_enable, filter_linear_mipmap;
uniform sampler2D paint_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec2 uv_offset = vec2(0.0);
uniform float seed_v = 0.0;
uniform float normal_strength = 0.55;
uniform float snow_amount = 0.0;
uniform float snow_strength = 0.0;
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform vec3 sparkle_color : source_color = vec3(1.0, 0.95, 0.86);
uniform float sparkle_amount = 1.0;
uniform vec3 shade_tint : source_color = vec3(0.58, 0.67, 0.84);
// distance haze (batch 69): aerial perspective matching the
// ground / facades / leaves / skyline (batches 66-68), warm
// toward the sunset azimuth. haze_strength 0 = untouched, so
// near parts never wash out; only distant-attraction materials
// opt in via _haze_opt_in.
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 0.0;
varying vec3 world_pos;
varying vec3 wnormal;
float pw_hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float pw_vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(pw_hash12(i), pw_hash12(i + vec2(1, 0)), f.x),
			mix(pw_hash12(i + vec2(0, 1)), pw_hash12(i + vec2(1, 1)), f.x), f.y);
}
float pw_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * pw_vnoise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
float pw_snow_height(vec2 p) {
	return pw_fbm(p * 0.55) * 0.75 + pw_vnoise(p * 5.5 + 13.1) * 0.25;
}
void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec2 uv = UV / 0.55 + uv_offset;
	vec3 wood = texture(wood_tex, uv).rgb;
	float lum = dot(wood, vec3(0.299, 0.587, 0.114));
	float grain = clamp(0.52 + 0.46 * pow(lum / 0.055, 0.5),
		0.70, 1.24);
	float ao = texture(wood_ao, uv).r;
	float macro = texture(macro_tex, uv * 0.45 + seed_v).r;
	vec3 paint = tint * grain * mix(0.94, 1.03, macro);
	paint *= mix(0.90, 1.0, ao);
	float wear = texture(paint_tex, uv * 0.7 + seed_v).r;
	float chip = smoothstep(0.60, 0.78, wear)
		* smoothstep(0.45, 0.70, macro);
	chip = clamp(chip * 1.1, 0.0, 0.35);
	vec3 bare = wood * 3.2;
	vec3 alb = mix(paint, bare, chip);
	// winter snow cap on upward faces (batch 58): world-space
	// drift field shared with the ground snow, lodged in the
	// wood AO / paint chips; bare paint reads frozen-damp
	float pw_cover = 0.0;
	float pw_crust = 0.0;
	float pw_top = 0.0;
	vec2 pw_sp = world_pos.xz;
	vec3 pw_dn = vec3(0.0, 1.0, 0.0);
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		pw_top = smoothstep(0.35, 0.75, wnormal.y);
		float drift = pw_fbm(pw_sp * 0.55);
		float grain = pw_vnoise(pw_sp * 22.0 + 4.7);
		float e = 0.07;
		float h0 = pw_snow_height(pw_sp);
		float hx = pw_snow_height(pw_sp + vec2(e, 0.0));
		float hz = pw_snow_height(pw_sp + vec2(0.0, e));
		pw_dn = normalize(vec3(
				-(hx - h0) / e * 0.30, 1.0,
				-(hz - h0) / e * 0.30));
		float drift_n = smoothstep(0.22, 0.78, drift);
		vec3 pw_alb = mix(vec3(0.29, 0.37, 0.52),
				vec3(0.47, 0.52, 0.60), drift_n) * 1.18;
		pw_alb *= 0.95 + grain * 0.08;
		float hollow = smoothstep(0.60, 0.28, drift);
		pw_alb = mix(pw_alb, shade_tint * 0.55, hollow * 0.65);
		pw_crust = smoothstep(0.58, 0.82, pw_fbm(pw_sp * 0.9 + 31.0));
		float joint_snow = max(smoothstep(0.78, 0.38, ao),
				chip * 1.6) * 0.30;
		float cap = 0.80 + smoothstep(0.30, 0.58,
				drift * 0.80 + macro * 0.30) * 0.20;
		pw_cover = snow_amount * snow_strength * pw_top * clamp(
				cap + joint_snow * (0.45 + 0.55 * drift_n),
				0.0, 1.0);
		alb = mix(alb, alb * vec3(0.72, 0.76, 0.88),
				snow_amount * pw_top * (1.0 - pw_cover) * 0.50);
		alb = mix(alb, pw_alb, pw_cover * 0.96);
	}
	ALBEDO = alb * COLOR.rgb;
	NORMAL_MAP = texture(wood_normal, uv).rgb;
	NORMAL_MAP_DEPTH = normal_strength * (1.0 - chip * 0.5)
			* (1.0 - pw_cover * 0.85);
	ROUGHNESS = clamp(mix(0.42
		+ (texture(wood_rough, uv).r - 0.6) * 0.25,
		0.82, chip), 0.30, 0.9);
	METALLIC = 0.02;
	AO = mix(ao, 1.0, 0.4);
	AO_LIGHT_AFFECT = 0.4;
	SPECULAR = 0.6;
	if (snow_amount > 0.001 && snow_strength > 0.001) {
		// frozen sheen where the snow wore off the paint
		float damp = pw_top * (1.0 - pw_cover);
		ROUGHNESS = mix(ROUGHNESS, 0.34, damp * 0.50);
		SPECULAR = mix(SPECULAR, 0.65, damp * 0.55);
	}
	if (pw_cover > 0.001) {
		NORMAL = normalize(mix(NORMAL,
				normalize(mat3(VIEW_MATRIX) * pw_dn),
				pw_cover * pw_top));
		ROUGHNESS = mix(ROUGHNESS, mix(0.68, 0.38, pw_crust),
				pw_cover);
		SPECULAR = mix(SPECULAR, 0.42, pw_cover);
		BACKLIGHT = shade_tint * 0.14 * pw_cover;
		vec3 to_cam = CAMERA_POSITION_WORLD - world_pos;
		float dist = length(to_cam);
		vec3 view_dir = to_cam / max(dist, 0.001);
		vec2 cell = floor(pw_sp * 55.0);
		float hc = pw_hash12(cell);
		vec3 facet = normalize(pw_dn + vec3(
				pw_hash12(cell + 17.0) - 0.5,
				pw_hash12(cell + 29.0) - 0.5,
				pw_hash12(cell + 43.0) - 0.5) * 1.1);
		vec3 hv = normalize(normalize(sun_dir) + view_dir);
		float glint = pow(max(dot(facet, hv), 0.0), 80.0)
				* step(0.92, hc) * sparkle_amount * pw_cover
				* exp(-dist * 0.05);
		EMISSION = sparkle_color * glint * 2.4;
	}
	// distance haze melt (batch 69, see uniforms)
	float cam_dist = length(world_pos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = world_pos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		AO = mix(AO, 1.0, haze_f);
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		NORMAL_MAP_DEPTH *= 1.0 - haze_f;
		BACKLIGHT *= 1.0 - haze_f;
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn LINE_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D paint_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D paint_ao : repeat_enable, filter_linear_mipmap;
uniform sampler2D paint_rough : repeat_enable, filter_linear_mipmap;
uniform sampler2D paint_normal : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D substrate_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 paint_color : source_color = vec3(0.93, 0.93, 0.90);
uniform float seed_v = 0.0;
varying vec3 wpos;
varying vec3 wnormal;
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec2 uv = wpos.xz / 1.6 + seed_v;
	vec2 uv_big = wpos.xz / 6.5 + vec2(0.37, 0.61) + seed_v;
	float wear_tex = texture(paint_tex, uv).r;
	float ao = texture(paint_ao, uv).r;
	float macro = texture(macro_tex, wpos.xz / 4.3 + seed_v).r;
	float macro2 = texture(macro_tex, uv_big).r;
	// chips only where the photographed paint is fully gone AND
	// the macro wear field agrees: small worn patches, not ruin
	float chip = smoothstep(0.55, 0.72, wear_tex)
			* smoothstep(0.38, 0.65, macro);
	chip = clamp(chip * 1.6, 0.0, 0.85);
	// shoe scuffs: dark streaks stretched along the platform (x)
	float scuff = texture(macro_tex,
			vec2(wpos.x / 2.8, wpos.z / 0.35) + seed_v * 2.3).r;
	float scuff_amt = smoothstep(0.52, 0.82, scuff) * 0.42;
	vec3 substrate = texture(substrate_tex, wpos.xz / 2.4).rgb
			* vec3(0.82, 0.80, 0.76);
	vec3 paint = paint_color * mix(0.66, 1.08, wear_tex)
			* mix(0.88, 1.04, macro2);
	paint *= 1.0 - scuff_amt;
	paint *= mix(0.90, 1.0, ao);
	vec3 alb = mix(paint, substrate, chip);
	ALBEDO = alb * COLOR.rgb;
	vec3 tn = texture(paint_normal, uv).rgb * 2.0 - 1.0;
	vec3 world_n = normalize(wnormal
			+ vec3(tn.x, 0.0, -tn.y) * 0.35 * (1.0 - chip));
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(mix(texture(paint_rough, uv).r * 0.85 + 0.25,
			0.95, chip), 0.35, 1.0);
	METALLIC = 0.0;
	AO = mix(ao, 1.0, 0.4);
	AO_LIGHT_AFFECT = 0.4;
	SPECULAR = 0.35;
}
"##) }
pub fn CONCRETE_SHADER() -> V { V::from(r##"
shader_type spatial;
uniform sampler2D albedo_tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D normal_tex : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D roughness_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D ao_tex : repeat_enable, filter_linear_mipmap;
uniform sampler2D macro_tex : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(1.0);
uniform vec2 tile_m = vec2(2.4, 2.4);
uniform float normal_strength = 0.8;
uniform float rough_mul = 1.0;
uniform float joint_strength = 0.0;
uniform float crack_strength = 0.5;
uniform float seed_v = 0.0;
// distance haze (batch 67): aerial perspective matching the
// ground melt (batch 66) so distant buildings / trees stop
// floating saturated over the hazed ground; warm toward the
// sun's azimuth at sunset, driven from _update_daylight
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform float sunset_amount = 0.0;
uniform float haze_energy = 1.0;
uniform float haze_begin = 60.0;
uniform float haze_end = 220.0;
uniform float haze_strength = 0.0;  // roof parts opt in (67)
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);

varying vec3 wpos;
varying vec3 wnormal;
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 an = abs(wnormal);
	vec3 blend = pow(an, vec3(6.0));
	blend /= blend.x + blend.y + blend.z;
	vec2 uvx = vec2(wpos.z / tile_m.x, wpos.y / tile_m.y);
	vec2 uvy = vec2(wpos.x / tile_m.x, wpos.z / tile_m.y);
	vec2 uvz = vec2(wpos.x / tile_m.x, wpos.y / tile_m.y);
	// rotated large-scale second sample breaks the tile repeat
	mat2 rot = mat2(vec2(0.8, -0.6), vec2(0.6, 0.8));
	vec2 uv2 = rot * (wpos.xz / (tile_m * 2.9)) + vec2(0.43, 0.71)
			+ seed_v;
	float macro = texture(macro_tex, wpos.xz / 23.0 + seed_v).r;
	float b = smoothstep(0.34, 0.66, macro) * 0.55 * blend.y;
	vec3 alb = texture(albedo_tex, uvx).rgb * blend.x
			+ texture(albedo_tex, uvy).rgb * blend.y
			+ texture(albedo_tex, uvz).rgb * blend.z;
	alb = mix(alb, texture(albedo_tex, uv2).rgb, b);
	float ao = texture(ao_tex, uvx).r * blend.x
			+ texture(ao_tex, uvy).r * blend.y
			+ texture(ao_tex, uvz).r * blend.z;
	float rough = texture(roughness_tex, uvx).r * blend.x
			+ texture(roughness_tex, uvy).r * blend.y
			+ texture(roughness_tex, uvz).r * blend.z;
	alb *= tint;
	// large weather stains + fine grime mottle (world scale)
	float macro2 = texture(macro_tex,
			vec2(wpos.x - wpos.z, wpos.y) / 3.7
			+ vec2(0.31, 0.57) + seed_v).r;
	alb *= mix(0.80, 1.07, macro) * mix(0.90, 1.04, macro2);
	// hairline cracks: thin dark veins where stretched noise crosses
	// its midline, mostly on up-facing slabs
	float cn = texture(macro_tex,
			vec2((wpos.x + wpos.z) / 1.35, (wpos.x - wpos.z) / 1.35)
			+ seed_v * 1.7).r;
	float crack = (1.0 - smoothstep(0.0, 0.035, abs(cn - 0.5)))
			* smoothstep(0.35, 0.75, macro2);
	alb *= 1.0 - crack * crack_strength
			* mix(0.35, 1.0, smoothstep(0.3, 0.85, an.y));
	// expansion joints on up-facing concrete, 3 m grid in world space
	vec2 jp = abs(fract(wpos.xz / 3.0) - 0.5) * 3.0;
	float joint = (1.0 - smoothstep(0.012, 0.045, min(jp.x, jp.y)))
			* smoothstep(0.55, 0.9, an.y) * joint_strength;
	alb *= 1.0 - joint * 0.45;
	rough = mix(rough, 1.0, joint);
	// rain streaks down vertical faces + dirt splash at ground line
	float streak = texture(macro_tex,
			vec2((wpos.x + wpos.z) / 0.5, wpos.y / 6.0)).r;
	alb *= mix(1.0, mix(0.86, 1.0, streak), 1.0 - an.y);
	alb *= mix(0.70, 1.0, smoothstep(0.0, 0.9, wpos.y));
	ALBEDO = alb * COLOR.rgb;
	vec3 tnx = texture(normal_tex, uvx).rgb * 2.0 - 1.0;
	vec3 tny = texture(normal_tex, uvy).rgb * 2.0 - 1.0;
	vec3 tnz = texture(normal_tex, uvz).rgb * 2.0 - 1.0;
	float sx = sign(wnormal.x + 0.0001);
	float sy = sign(wnormal.y + 0.0001);
	float sz = sign(wnormal.z + 0.0001);
	vec3 wn = vec3(sx * tnx.z, tnx.y, -sx * tnx.x) * blend.x
			+ vec3(tny.x, sy * tny.z, -sy * tny.y) * blend.y
			+ vec3(sz * tnz.x, tnz.y, sz * tnz.z) * blend.z;
	vec3 world_n = normalize(wnormal + (normalize(wn) - wnormal)
			* normal_strength);
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);
	ROUGHNESS = clamp(rough * rough_mul, 0.55, 1.0);
	AO = ao;
	AO_LIGHT_AFFECT = 0.55;
	SPECULAR = 0.30;
	// distance haze melt (batch 67, see uniforms)
	float cam_dist = length(wpos - CAMERA_POSITION_WORLD);
	float haze_f = pow(smoothstep(haze_begin, haze_end, cam_dist),
			0.75) * 0.60 * haze_strength;
	if (haze_f > 0.001) {
		vec2 to_frag = wpos.xz - CAMERA_POSITION_WORLD.xz;
		float az = max(dot(to_frag / max(length(to_frag), 0.001),
				normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
		vec3 haze = mix(haze_color, sunset_color,
				pow(az, 2.2) * sunset_amount * 0.45);
		ALBEDO = mix(ALBEDO, haze, haze_f);
		AO = mix(AO, 1.0, haze_f);
		ROUGHNESS = mix(ROUGHNESS, 1.0, haze_f);
		SPECULAR = mix(SPECULAR, 0.0, haze_f);
		EMISSION += haze * haze_energy * haze_f * 0.32;
	}
}
"##) }
pub fn CLOUD_SHADER() -> V { V::from(r##"
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_back, unshaded, fog_disabled;
uniform vec4 top_color : source_color = vec4(0.97, 0.98, 1.0, 1.0);
uniform vec4 bottom_color : source_color = vec4(0.60, 0.66, 0.78, 1.0);
uniform vec4 rim_color : source_color = vec4(1.0, 0.90, 0.75, 1.0);
uniform vec3 sun_dir = vec3(0.0, 1.0, 0.0);
uniform float density = 0.90;
uniform float puff_seed = 0.0;
uniform float puff_radius = 6.0;
uniform float puff_alpha = 1.0;
varying vec3 lpos;
varying vec3 wnormal;
float hash13(vec3 p) {
	p = fract(p * 0.3183099 + vec3(0.1, 0.17, 0.13));
	p *= 17.0;
	return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
float vnoise(vec3 p) {
	vec3 i = floor(p);
	vec3 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(
		mix(mix(hash13(i), hash13(i + vec3(1, 0, 0)), f.x),
			mix(hash13(i + vec3(0, 1, 0)), hash13(i + vec3(1, 1, 0)), f.x), f.y),
		mix(mix(hash13(i + vec3(0, 0, 1)), hash13(i + vec3(1, 0, 1)), f.x),
			mix(hash13(i + vec3(0, 1, 1)), hash13(i + vec3(1, 1, 1)), f.x), f.y),
		f.z);
}
float fbm(vec3 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 4; k++) {
		v += a * vnoise(p);
		p = p * 2.03 + vec3(11.3, 7.9, 5.1);
		a *= 0.5;
	}
	return v;
}
void vertex() {
	lpos = VERTEX;
	wnormal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	float ndv = abs(dot(normalize(NORMAL), normalize(VIEW)));
	vec3 np = lpos * 0.65 + vec3(puff_seed * 17.0, puff_seed * 9.0,
			puff_seed * 23.0);
	float billow = fbm(np) * 0.75 + fbm(np * 2.7 + 4.7) * 0.35;
	float core = pow(ndv, 0.9);
	float a = smoothstep(0.02, 0.78, core * (0.55 + 0.80 * billow));
	float h = clamp(lpos.y / puff_radius * 0.5 + 0.5, 0.0, 1.0);
	vec3 col = mix(bottom_color.rgb, top_color.rgb, pow(h, 1.25));
	col *= 0.78 + 0.42 * billow;
	float sun_face = clamp(dot(wnormal, normalize(sun_dir)) * 0.5 + 0.5,
			0.0, 1.0);
	col = mix(col, col * rim_color.rgb * 1.25, pow(sun_face, 2.0) * 0.35);
	col += rim_color.rgb * pow(1.0 - ndv, 3.0) * pow(sun_face, 3.0) * 0.35;
	ALBEDO = col;
	ALPHA = clamp(a * density * puff_alpha, 0.0, 1.0);
}
"##) }
pub fn SKY_SHADER() -> V { V::from(r##"
shader_type sky;
render_mode use_half_res_pass;

uniform vec3 top_color : source_color = vec3(0.18, 0.40, 0.68);
uniform vec3 horizon_color : source_color = vec3(0.60, 0.73, 0.85);
uniform vec3 ground_color : source_color = vec3(0.40, 0.44, 0.46);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.26);
uniform vec3 sun_color : source_color = vec3(1.0, 0.95, 0.86);
uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform float energy = 1.0;
uniform float sunset_amount = 0.0;
uniform float sun_visibility = 1.0;
uniform float haze_amount = 0.55;

void sky() {
	vec3 dir = EYEDIR;
	float h = dir.y;
	// vertical gradient: horizon colour only hugs the skyline,
	// the zenith keeps its blue even at noon
	float grad = pow(clamp(h, 0.0, 1.0), 0.30);
	vec3 col = mix(horizon_color, top_color, grad);
	// below the horizon: ground haze darkening downward
	col = mix(col, ground_color, smoothstep(0.0, -0.18, h));
	// sunset gathering: warm band concentrated around the sun's
	// azimuth, fading with height; opposite sky stays cool
	vec2 flat_dir = dir.xz;
	float flat_len = max(length(flat_dir), 0.0001);
	vec2 sun_flat = normalize(sun_dir.xz + vec2(0.0001, 0.0));
	float az = max(dot(flat_dir / flat_len, sun_flat), 0.0);
	float band = exp(-max(h, 0.0) * 4.0);
	col = mix(col, sunset_color,
			clamp(pow(az, 2.2) * band * sunset_amount, 0.0, 0.95));
	// horizon haze: the skyline melts into the fog colour
	float haze = exp(-abs(h) * 8.0) * haze_amount;
	col = mix(col, haze_color, clamp(haze, 0.0, 0.85));
	// sun disc + tiered glare (HDR so medium+ glow can bloom it;
	// the shader tiers still read on low/Web without post glow)
	float cosang = max(dot(dir, normalize(sun_dir)), 0.0);
	float disc = smoothstep(0.99925, 0.99972, cosang);
	float glare = pow(cosang, 900.0) * 1.6
			+ pow(cosang, 110.0) * 0.42
			+ pow(cosang, 9.0) * 0.13;
	col += sun_color * (disc * 3.2 + glare) * sun_visibility;
	COLOR = col * energy;
}
"##) }
pub fn HORIZON_SHADER() -> V { V::from(r##"
shader_type spatial;
render_mode unshaded, cull_disabled, fog_disabled;

uniform vec3 haze_color : source_color = vec3(0.66, 0.76, 0.84);
uniform vec3 sunset_color : source_color = vec3(1.0, 0.50, 0.24);
uniform vec3 ground_color : source_color = vec3(0.30, 0.48, 0.24);
uniform vec3 tree_color : source_color = vec3(0.13, 0.29, 0.16);
uniform vec3 sun_dir = vec3(0.0, 0.85, 0.45);
uniform float sunset_amount = 0.0;
uniform float energy = 1.0;
uniform float haze_begin = 70.0;
uniform float haze_end = 240.0;
varying vec3 wpos;
varying vec2 kind_uv;

float hz_hash(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}
float hz_noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hz_hash(i), hz_hash(i + vec2(1, 0)), f.x),
			mix(hz_hash(i + vec2(0, 1)), hz_hash(i + vec2(1, 1)), f.x), f.y);
}
float hz_fbm(vec2 p) {
	float v = 0.0;
	float a = 0.55;
	for (int k = 0; k < 3; k++) {
		v += a * hz_noise(p);
		p = p * 2.13 + vec2(7.3, 3.1);
		a *= 0.5;
	}
	return v;
}
void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	kind_uv = UV;
}
void fragment() {
	float dist = length(wpos - CAMERA_POSITION_WORLD);
	vec2 to_frag = wpos.xz - CAMERA_POSITION_WORLD.xz;
	float az = max(dot(to_frag / max(length(to_frag), 0.001),
			normalize(sun_dir.xz + vec2(0.0001, 0.0))), 0.0);
	vec3 haze = mix(haze_color, sunset_color,
			pow(az, 2.2) * sunset_amount * 0.55);
	float haze_f = pow(smoothstep(haze_begin, haze_end, dist), 1.35);
	vec3 col;
	if (kind_uv.x < 0.5) {
		// far fields: big soft patches (meadow / ploughed /
		// woodland) that dissolve into haze before the rim
		float patch = hz_fbm(wpos.xz * 0.011);
		float patch2 = hz_fbm(wpos.xz * 0.045 + 19.0);
		vec3 field = ground_color * (0.72 + patch * 0.62)
				* (0.88 + patch2 * 0.24);
		col = mix(field, haze, clamp(haze_f * 1.02, 0.0, 0.985));
	} else {
		// tree-line ribbon: canopy profile from layered
		// angular noise (direction-vector domain, so the
		// atan seam never shows), individual crown bumps
		// from the high-frequency layer
		bool far_ring = kind_uv.x > 1.5;
		vec2 dir2 = normalize(wpos.xz + vec2(0.001, 0.0));
		float seed = far_ring ? 47.0 : 13.0;
		float profile = (far_ring ? 17.5 : 13.0)
				+ (hz_fbm(dir2 * 6.0 + seed) - 0.5) * 7.0
				+ (hz_fbm(dir2 * 21.0 + seed * 1.7) - 0.5) * 3.6
				+ (hz_noise(dir2 * 85.0 + seed * 3.1) - 0.5) * 2.2;
		if (wpos.y > profile) {
			discard;
		}
		float mottle = hz_fbm(vec2(dir2.x * 46.0 + dir2.y * 38.0,
				wpos.y * 0.45) + seed);
		vec3 canopy = tree_color * (0.62 + mottle * 0.85);
		// darker trunk shadow at the base, sun-warmed rim
		// where the crowns catch the low sun
		canopy *= mix(0.55, 1.0, smoothstep(0.0, 6.0, wpos.y));
		float rim = smoothstep(profile - 2.6, profile, wpos.y);
		canopy = mix(canopy, sunset_color * 0.85,
				rim * pow(az, 2.0) * sunset_amount * 0.45);
		float melt = far_ring ? 0.36 + haze_f * 0.48
				: 0.16 + haze_f * 0.48;
		col = mix(canopy, haze, clamp(melt, 0.0, 0.96));
	}
	ALBEDO = col * energy;
}
"##) }
pub fn OSS_TREES() -> V { V::array(vec![V::from(r##"CommonTree_1"##), V::from(r##"CommonTree_2"##), V::from(r##"CommonTree_3"##), V::from(r##"CommonTree_4"##), V::from(r##"CommonTree_5"##), V::from(r##"Pine_1"##), V::from(r##"Pine_2"##), V::from(r##"Pine_3"##), V::from(r##"Pine_4"##), V::from(r##"Pine_5"##)]) }
pub fn GATE_Z() -> V { V::from(1.05f64) }
pub fn GATE_HALF() -> V { V::from(0.75f64) }
pub fn STAFF_POST_POS() -> V { gd_dict(vec![(V::from(r##"operator"##), V::array(vec![V::from(Vector3::new(gd_f32(5.05), gd_f32(PLATFORM_Y()), gd_f32(4.15))), V::from(std::f64::consts::PI)])), (V::from(r##"guide"##), V::array(vec![V::from(Vector3::new(gd_f32(10.6), gd_f32(0), gd_f32(17.0))), V::from(0.7f64)])), (V::from(r##"complaint"##), V::array(vec![V::from(Vector3::new(gd_f32(-9.85), gd_f32(PLATFORM_Y()), gd_f32(4.35))), V::from(std::f64::consts::PI)])), (V::from(r##"cleaning"##), V::array(vec![V::from(Vector3::new(gd_f32(-8.2), gd_f32(0), gd_f32(10.9))), V::from(0.45f64)])), (V::from(r##"shop"##), V::array(vec![V::from(Vector3::new(gd_f32(-13.55), gd_f32(0), gd_f32(13.15))), (V::from(std::f64::consts::PI) / V::from(2i64))])), (V::from(r##"maintenance"##), V::array(vec![V::from(Vector3::new(gd_f32(11.20), gd_f32(PLATFORM_Y()), gd_f32(5.95))), ((-V::from(std::f64::consts::PI)) / V::from(2i64))])), (V::from(r##""##), V::array(vec![V::from(Vector3::new(gd_f32(-6.2), gd_f32(PLATFORM_Y()), gd_f32(8.25))), V::from(std::f64::consts::PI)]))]) }
pub fn STAFF_NAMES() -> V { V::array(vec![V::from(r##"佐藤 葵"##), V::from(r##"鈴木 健"##), V::from(r##"高橋 美咲"##), V::from(r##"田中 翔"##), V::from(r##"伊藤 凛"##), V::from(r##"渡辺 大地"##), V::from(r##"山本 さくら"##), V::from(r##"中村 悠"##), V::from(r##"小林 楓"##), V::from(r##"加藤 陸"##), V::from(r##"吉田 澪"##), V::from(r##"山田 颯"##), V::from(r##"佐々木 結"##), V::from(r##"山口 拓"##), V::from(r##"松本 杏"##), V::from(r##"井上 駿"##), V::from(r##"木村 桃"##), V::from(r##"林 蒼"##), V::from(r##"斎藤 雫"##), V::from(r##"清水 蓮"##), V::from(r##"山崎 栞"##), V::from(r##"森 陽翔"##), V::from(r##"池田 菜々"##), V::from(r##"橋本 湊"##), V::from(r##"阿部 紬"##), V::from(r##"石川 樹"##), V::from(r##"前田 澪奈"##), V::from(r##"藤田 空"##), V::from(r##"小川 律"##), V::from(r##"後藤 梢"##)]) }
pub fn RB_FEMALE() -> V { V::array(vec![V::from(r##"Female_Adult_01"##), V::from(r##"Female_Adult_02"##), V::from(r##"Female_Adult_03"##), V::from(r##"Female_Adult_05"##), V::from(r##"Female_Adult_07"##), V::from(r##"Female_Adult_08"##), V::from(r##"Female_Adult_11"##), V::from(r##"Female_Adult_12"##), V::from(r##"Female_Adult_13"##), V::from(r##"Female_Adult_15"##), V::from(r##"Female_Adult_17"##)]) }
pub fn RB_MALE() -> V { V::array(vec![V::from(r##"Male_Adult_01"##), V::from(r##"Male_Adult_02"##), V::from(r##"Male_Adult_04"##), V::from(r##"Male_Adult_05"##), V::from(r##"Male_Adult_06"##), V::from(r##"Male_Adult_07"##), V::from(r##"Male_Adult_08"##), V::from(r##"Male_Adult_09"##), V::from(r##"Male_Adult_10"##), V::from(r##"Male_Adult_11"##), V::from(r##"Male_Adult_12"##), V::from(r##"Male_Adult_13"##), V::from(r##"Male_Adult_14"##), V::from(r##"Male_Adult_16"##), V::from(r##"Male_Adult_17"##), V::from(r##"Male_Adult_18"##), V::from(r##"Male_Adult_20"##)]) }
pub fn SECOND_COASTER_COST() -> V { V::from(4500i64) }
pub fn EDITOR_PARTS() -> V { V::array(vec![gd_dict(vec![(V::from(r##"id"##), V::from(r##"straight"##)), (V::from(r##"ja"##), V::from(r##"直線"##)), (V::from(r##"en"##), V::from(r##"Straight"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"curve_l"##)), (V::from(r##"ja"##), V::from(r##"左カーブ"##)), (V::from(r##"en"##), V::from(r##"Left curve"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"curve_r"##)), (V::from(r##"ja"##), V::from(r##"右カーブ"##)), (V::from(r##"en"##), V::from(r##"Right curve"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"up"##)), (V::from(r##"ja"##), V::from(r##"上り坂"##)), (V::from(r##"en"##), V::from(r##"Up slope"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"down"##)), (V::from(r##"ja"##), V::from(r##"下り坂"##)), (V::from(r##"en"##), V::from(r##"Down slope"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"hill"##)), (V::from(r##"ja"##), V::from(r##"丘"##)), (V::from(r##"en"##), V::from(r##"Hill"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"drop"##)), (V::from(r##"ja"##), V::from(r##"ドロップ"##)), (V::from(r##"en"##), V::from(r##"Drop"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"bank"##)), (V::from(r##"ja"##), V::from(r##"バンクカーブ"##)), (V::from(r##"en"##), V::from(r##"Banked curve"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"loop"##)), (V::from(r##"ja"##), V::from(r##"ループ"##)), (V::from(r##"en"##), V::from(r##"Loop"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"corkscrew"##)), (V::from(r##"ja"##), V::from(r##"コークスクリュー"##)), (V::from(r##"en"##), V::from(r##"Corkscrew"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"zero_g"##)), (V::from(r##"ja"##), V::from(r##"ゼロGロール"##)), (V::from(r##"en"##), V::from(r##"Zero-G roll"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"helix"##)), (V::from(r##"ja"##), V::from(r##"ヘリックス"##)), (V::from(r##"en"##), V::from(r##"Helix"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"tunnel"##)), (V::from(r##"ja"##), V::from(r##"トンネル"##)), (V::from(r##"en"##), V::from(r##"Tunnel"##))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"lsm"##)), (V::from(r##"ja"##), V::from(r##"LSMランチ"##)), (V::from(r##"en"##), V::from(r##"LSM launch"##))])]) }
pub fn AUDIO_RATE() -> V { V::from(22050i64) }
pub fn BGM_RATE() -> V { V::from(14000i64) }
pub fn BGM_NAMES_JA() -> V { V::array(vec![V::from("朝の園路"), V::from("遺跡の昼下がり"), V::from("夕方の観覧車")]) }
pub fn BGM_NAMES_EN() -> V { V::array(vec![V::from("Morning Path"), V::from("Ruins Afternoon"), V::from("Evening Ferris Wheel")]) }
pub fn STICK_RADIUS() -> V { V::from(84.0f64) }
pub fn STICK_KNOB_TRAVEL() -> V { V::from(56.0f64) }
pub fn DECOR_LIMIT() -> V { V::from(120i64) }
pub fn DECOR_COLORS() -> V { V::array(vec![V::from(Color::from_rgb(gd_f32(0.78), gd_f32(0.22), gd_f32(0.18))), V::from(Color::from_rgb(gd_f32(0.90), gd_f32(0.50), gd_f32(0.16))), V::from(Color::from_rgb(gd_f32(0.92), gd_f32(0.72), gd_f32(0.18))), V::from(Color::from_rgb(gd_f32(0.30), gd_f32(0.62), gd_f32(0.32))), V::from(Color::from_rgb(gd_f32(0.14), gd_f32(0.55), gd_f32(0.55))), V::from(Color::from_rgb(gd_f32(0.22), gd_f32(0.42), gd_f32(0.78))), V::from(Color::from_rgb(gd_f32(0.52), gd_f32(0.34), gd_f32(0.72))), V::from(Color::from_rgb(gd_f32(0.90), gd_f32(0.54), gd_f32(0.66))), V::from(Color::from_rgb(gd_f32(0.94), gd_f32(0.91), gd_f32(0.84))), V::from(Color::from_rgb(gd_f32(0.48), gd_f32(0.32), gd_f32(0.20))), V::from(Color::from_rgb(gd_f32(0.16), gd_f32(0.16), gd_f32(0.18))), V::from(Color::from_rgb(gd_f32(0.85), gd_f32(0.64), gd_f32(0.20)))]) }
pub fn DECOR_COLOR_NAMES() -> V { V::array(vec![V::from(r##"赤"##), V::from(r##"橙"##), V::from(r##"黄"##), V::from(r##"緑"##), V::from(r##"青緑"##), V::from(r##"青"##), V::from(r##"紫"##), V::from(r##"桃"##), V::from(r##"白"##), V::from(r##"茶"##), V::from(r##"黒"##), V::from(r##"金"##)]) }
pub fn DECOR_SCALES() -> V { V::array(vec![V::from(0.8f64), V::from(1.0f64), V::from(1.25f64)]) }
pub fn THEME_DEFS() -> V { V::array(vec![gd_dict(vec![(V::from(r##"id"##), V::from(r##"ruins"##)), (V::from(r##"name"##), V::from(r##"遺跡"##)), (V::from(r##"en"##), V::from(r##"Ruins"##)), (V::from(r##"built"##), V::from(true)), (V::from(r##"rail"##), V::from(-1i64)), (V::from(r##"support"##), V::from(-1i64)), (V::from(r##"car"##), V::from(0i64)), (V::from(r##"accent"##), V::from(11i64)), (V::from(r##"names"##), V::array(vec![V::from(r##"遺跡探検トロッコ"##), V::from(r##"神殿トロッコ"##), V::from(r##"ジャングル探検号"##), V::from(r##"黄金遺跡号"##), V::from(r##"石像トロッコ"##), V::from(r##"探検トロッコ"##), V::from(r##"遺跡急行"##), V::from(r##"トロッコ探検隊"##)]))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"pirate"##)), (V::from(r##"name"##), V::from(r##"海賊港"##)), (V::from(r##"en"##), V::from(r##"Pirate Port"##)), (V::from(r##"built"##), V::from(true)), (V::from(r##"rail"##), V::from(4i64)), (V::from(r##"support"##), V::from(9i64)), (V::from(r##"car"##), V::from(1i64)), (V::from(r##"accent"##), V::from(8i64)), (V::from(r##"names"##), V::array(vec![V::from(r##"海賊港トロッコ"##), V::from(r##"黒潮号"##), V::from(r##"宝島急行"##), V::from(r##"キャプテン号"##), V::from(r##"難破船トロッコ"##), V::from(r##"錨トロッコ"##), V::from(r##"七つの海号"##), V::from(r##"ラム酒トロッコ"##)]))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"snow"##)), (V::from(r##"name"##), V::from(r##"雪山ロッジ"##)), (V::from(r##"en"##), V::from(r##"Snow Lodge"##)), (V::from(r##"built"##), V::from(true)), (V::from(r##"rail"##), V::from(5i64)), (V::from(r##"support"##), V::from(9i64)), (V::from(r##"car"##), V::from(1i64)), (V::from(r##"accent"##), V::from(8i64)), (V::from(r##"names"##), V::array(vec![V::from(r##"雪山ロッジ号"##), V::from(r##"粉雪急行"##), V::from(r##"白銀トロッコ"##), V::from(r##"暖炉トロッコ"##), V::from(r##"雪だるま号"##), V::from(r##"氷の急行"##), V::from(r##"山小屋ライナー"##), V::from(r##"吹雪トロッコ"##)]))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"future"##)), (V::from(r##"name"##), V::from(r##"未来都市"##)), (V::from(r##"en"##), V::from(r##"Future City"##)), (V::from(r##"built"##), V::from(true)), (V::from(r##"rail"##), V::from(4i64)), (V::from(r##"support"##), V::from(10i64)), (V::from(r##"car"##), V::from(2i64)), (V::from(r##"accent"##), V::from(7i64)), (V::from(r##"names"##), V::array(vec![V::from(r##"未来都市ライナー"##), V::from(r##"ネオン急行"##), V::from(r##"軌道トロッコ"##), V::from(r##"星屑ライナー"##), V::from(r##"ロケット号"##), V::from(r##"銀河急行"##), V::from(r##"ホログラム号"##), V::from(r##"月面ライナー"##)]))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"japanese"##)), (V::from(r##"name"##), V::from(r##"和風"##)), (V::from(r##"en"##), V::from(r##"Japanese"##)), (V::from(r##"built"##), V::from(true)), (V::from(r##"rail"##), V::from(0i64)), (V::from(r##"support"##), V::from(10i64)), (V::from(r##"car"##), V::from(1i64)), (V::from(r##"accent"##), V::from(11i64)), (V::from(r##"names"##), V::array(vec![V::from(r##"和風トロッコ"##), V::from(r##"鳥居急行"##), V::from(r##"竹林トロッコ"##), V::from(r##"提灯ライナー"##), V::from(r##"桜トロッコ"##), V::from(r##"五重塔急行"##), V::from(r##"太鼓ライナー"##), V::from(r##"月見トロッコ"##)]))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"candy"##)), (V::from(r##"name"##), V::from(r##"お菓子メルヘン"##)), (V::from(r##"en"##), V::from(r##"Candy Fairytale"##)), (V::from(r##"built"##), V::from(true)), (V::from(r##"rail"##), V::from(7i64)), (V::from(r##"support"##), V::from(8i64)), (V::from(r##"car"##), V::from(6i64)), (V::from(r##"accent"##), V::from(2i64)), (V::from(r##"names"##), V::array(vec![V::from(r##"お菓子トロッコ"##), V::from(r##"キャンディ急行"##), V::from(r##"メルヘン号"##), V::from(r##"砂糖菓子ライナー"##), V::from(r##"カップケーキ号"##), V::from(r##"グミ急行"##), V::from(r##"アイシング号"##), V::from(r##"夢菓子ライナー"##)]))]), gd_dict(vec![(V::from(r##"id"##), V::from(r##"western"##)), (V::from(r##"name"##), V::from(r##"西部劇"##)), (V::from(r##"en"##), V::from(r##"Western"##)), (V::from(r##"built"##), V::from(true)), (V::from(r##"rail"##), V::from(9i64)), (V::from(r##"support"##), V::from(9i64)), (V::from(r##"car"##), V::from(0i64)), (V::from(r##"accent"##), V::from(1i64)), (V::from(r##"names"##), V::array(vec![V::from(r##"西部トロッコ"##), V::from(r##"荒野急行"##), V::from(r##"保安官号"##), V::from(r##"夕陽ライナー"##), V::from(r##"カウボーイ号"##), V::from(r##"サボテン急行"##), V::from(r##"風車トロッコ"##), V::from(r##"金鉱ライナー"##)]))])]) }
pub fn THEME_UNLOCK_LVS() -> V { V::array(vec![V::from(6i64), V::from(7i64), V::from(8i64), V::from(9i64), V::from(10i64), V::from(10i64)]) }
pub fn THEME_UNLOCK_BASE() -> V { V::array(vec![V::from(0i64), V::from(1000i64), V::from(1500i64), V::from(2500i64), V::from(3500i64), V::from(5000i64)]) }
pub fn THEME_CHANGE_BASE() -> V { V::from(500i64) }
pub fn _UNIFY_STRUCT_PARAMS() -> V { V::array(vec![V::from(r##"mode"##), V::from(r##"kind"##), V::from(r##"local_space"##), V::from(r##"tile_m"##), V::from(r##"tile_aspect"##), V::from(r##"uv_scale"##), V::from(r##"seam_axis"##), V::from(r##"hem_amount"##), V::from(r##"use_colormap"##), V::from(r##"alpha"##), V::from(r##"emission_color"##), V::from(r##"petal_amount"##), V::from(r##"foam"##), V::from(r##"falling"##), V::from(r##"moss_strength"##), V::from(r##"wear_top"##), V::from(r##"oil_amount"##), V::from(r##"print_amount"##)]) }

pub fn QUEUE_PATH() -> V { V::array(vec![V::from(Vector3::new(gd_f32(12.8), gd_f32(0), gd_f32(18.1))), V::from(Vector3::new(gd_f32(8.8), gd_f32(0), gd_f32(18.1))), V::from(Vector3::new(gd_f32(8.8), gd_f32(0), gd_f32(11.6))), V::from(Vector3::new(gd_f32(5.9), gd_f32(0), gd_f32(11.6))), V::from(Vector3::new(gd_f32(5.9), gd_f32(0), gd_f32(16.9))), V::from(Vector3::new(gd_f32(3.0), gd_f32(0), gd_f32(16.9))), V::from(Vector3::new(gd_f32(3.0), gd_f32(0), gd_f32(11.6))), V::from(Vector3::new(gd_f32(0.1), gd_f32(0), gd_f32(11.6))), V::from(Vector3::new(gd_f32(0.1), gd_f32(0), gd_f32(16.9))), V::from(Vector3::new(gd_f32(-2.8), gd_f32(0), gd_f32(16.9))), V::from(Vector3::new(gd_f32(-2.8), gd_f32(0), gd_f32(11.6))), V::from(Vector3::new(gd_f32(-5.7), gd_f32(0), gd_f32(11.6))), V::from(Vector3::new(gd_f32(-5.7), gd_f32(0), gd_f32(16.9))), V::from(Vector3::new(gd_f32(-9.6), gd_f32(0), gd_f32(16.9))), V::from(Vector3::new(gd_f32(-11.0), gd_f32(0), gd_f32(15.3))), V::from(Vector3::new(gd_f32(-11.0), gd_f32(1.6), gd_f32(11.6))), V::from(Vector3::new(gd_f32(-11.0), PLATFORM_Y().0.try_to::<f32>().unwrap_or(0.0), gd_f32(8.3))), V::from(Vector3::new(gd_f32(-9.4), PLATFORM_Y().0.try_to::<f32>().unwrap_or(0.0), gd_f32(6.9)))]) }
pub fn FASTPASS_PATH() -> V { V::array(vec![V::from(Vector3::new(gd_f32(12.6), gd_f32(0), gd_f32(21.8))), V::from(Vector3::new(gd_f32(12.6), gd_f32(0), gd_f32(19.45))), V::from(Vector3::new(gd_f32(-9.6), gd_f32(0), gd_f32(19.45))), V::from(Vector3::new(gd_f32(-9.6), gd_f32(0), gd_f32(16.9))), V::from(Vector3::new(gd_f32(-11.0), gd_f32(0), gd_f32(15.3))), V::from(Vector3::new(gd_f32(-11.0), gd_f32(1.6), gd_f32(11.6))), V::from(Vector3::new(gd_f32(-11.0), PLATFORM_Y().0.try_to::<f32>().unwrap_or(0.0), gd_f32(8.3))), V::from(Vector3::new(gd_f32(-9.4), PLATFORM_Y().0.try_to::<f32>().unwrap_or(0.0), gd_f32(6.9)))]) }
