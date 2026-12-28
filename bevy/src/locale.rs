//! Static UI copy is keyed by the original Japanese labels. Dynamic labels use
//! two checked format strings so that numbers and names remain typed.
macro_rules! local_fmt {
    ($en:expr, $ja:literal, $english:literal $(,$arg:expr)* $(,)?) => {
        if $en {format!($english $(,$arg)*)}else{format!($ja $(,$arg)*)}
    };
}
pub fn text(en: bool, source: &str) -> &str {
    if !en {
        return source;
    }
    match source {
        "モーター化" => "Motor drive",
        "自動発車" => "Auto dispatch",
        "自動バー確認" => "Auto bar check",
        "集客アップ" => "Attract guests",
        "速度アップ" => "Speed boost",
        "スタッフトレーニング" => "Staff training",
        "物販効率" => "Shop efficiency",
        "未配置" => "Unassigned",
        "運転" => "Operator",
        "案内" => "Guide",
        "クレーム対応" => "Complaints",
        "清掃" => "Cleaning",
        "物販" => "Shop",
        "整備" => "Maintenance",
        "遺跡キーホルダー" => "Ruins key ring",
        "探検ハット" => "Explorer hat",
        "トロッコミニチュア" => "Mini mine cart",
        "石像ぬいぐるみ" => "Statue plush",
        "探検マップ" => "Explorer map",
        "黄金コインチョコ" => "Gold coin chocolate",
        "直線" => "Straight",
        "左カーブ" => "Left turn",
        "右カーブ" => "Right turn",
        "上り坂" => "Uphill",
        "下り坂" => "Downhill",
        "丘" => "Hill",
        "ドロップ" => "Drop",
        "バンクカーブ" => "Banked turn",
        "ループ" => "Loop",
        "コークスクリュー" => "Corkscrew",
        "ゼロGロール" => "Zero-G roll",
        "ヘリックス" => "Helix",
        "トンネル" => "Tunnel",
        "LSMランチ" => "LSM launch",
        "スチールのみ" => "Steel only",
        "1つ戻す" => "Undo",
        "最初から" => "Clear all",
        "プリセット" => "Presets",
        "カーブ" => "Curve",
        "編集に戻る" => "Back to editor",
        "追加メニュー" => "Add element",
        "2点目以降を選択してください" => "Select point 2 or later",
        "配置上限です" => "Placement limit reached",
        "選択中の点から次の点まで" => "From this point to the next",
        "配置済みを確認" => "View placed elements",
        "神殿トロッコ" => "Temple Cart",
        "自作コース" => "Custom track",
        "点編集へ" => "Edit points",
        "パーツ編集へ" => "Edit parts",
        "なし" => "None",
        "高さ ＋0.5 m" => "Height +0.5 m",
        "高さ −0.5 m" => "Height -0.5 m",
        "選択点の後に追加" => "Insert after selected point",
        "選択点を取り除く" => "Remove selected point",
        "スチール" => "Steel",
        "木" => "Wood",
        "コイン不足" => "Not enough coins",
        "点は8-24個にしてください" => "Use 8-24 points",
        "最初の点には配置できません" => "No elements on the first point",
        "ギミックは8個までです" => "Up to 8 elements",
        "高さ上限または点の距離を確認" => "Check height and point spacing",
        "試走中" => "Testing",
        "合格" => "Passed",
        "不合格" => "Failed",
        "建設前に試走してください" => "Run a test before building",
        "試走" => "Test run",
        "建設を確定" => "Confirm build",
        "キャンセル" => "Cancel",
        "遺跡探検トロッコ" => "Ruins Explorer",
        "試走完了" => "Test complete",
        "開園前　 T  テスト走行" => "Before opening   T  Test run",
        "停止中　Space 連打で再開" => "Stopped   Tap Space to restart",
        "巻き上げ中　Space 連打" => "Lift   Tap Space repeatedly",
        "走行中　 C  先頭車両視点" => "Running   C  Front view",
        "到着　操作盤でゲートを開けてください" => {
            "Arrived   Open the gate at the panel"
        }
        "ゲート開" => "Open gate",
        "ゲート閉" => "Close gate",
        "発車" => "Dispatch",
        "シグナル" => "Signal",
        "E 案内" => "E  Guide",
        "ゲートを開ける" => "Open the gate",
        "待ち列のグループに照準を合わせて E" => "Aim at a group and press E",
        "乗車中" => "Boarding",
        "全員乗車　ゲートを閉める" => "All aboard   Close the gate",
        "確認可能" => "In reach",
        "操作盤でシグナル" => "Press Signal on the panel",
        "シグナル済み　発車" => "Signal given   Dispatch",
        "安全バーのロック未確認で一時停止" => "Stopped for an unlocked safety bar",
        "降車中" => "Unloading",
        "　ロック未確認 もう一度 E" => "   Unlocked  Press E again",
        "晴れ" => "Sunny",
        "曇り" => "Cloudy",
        "雨" => "Rain",
        "グループ案内" => "Guide a group",
        "やめる" => "Cancel",
        "テスト走行する　T" => "Test run   T",
        "神殿トロッコ　試走中" => "Temple Cart testing",
        "開園する　Enter" => "Open park   Enter",
        "開園する（テスト走行が先です）" => "Complete a test run first",
        "音量・言語設定" => "Sound and language",
        "管理へ進む　Enter" => "Manage park   Enter",
        "閉園後　管理" => "Park management",
        "販売中" => "On sale",
        "停止中" => "Off",
        "強化" => "Upgrades",
        "スタッフ" => "Staff",
        "統計" => "Statistics",
        "装飾" => "Decorations",
        "地形編集" => "Terrain editor",
        "コースター" => "Coasters",
        "神殿トロッコ　料金・物販・撤去" => "Temple Cart fares, shop and removal",
        "次の日へ　Enter" => "Next day   Enter",
        "設備・スタッフ強化" => "Ride and staff upgrades",
        "購入済み" => "Purchased",
        "車両増結　購入済み" => "Extra cars purchased",
        "2編成化　購入済み" => "Second train purchased",
        "評判 Lv3 で雇用できます" => "Hire staff at reputation Lv3",
        "雇用・解雇" => "Hire or dismiss",
        "出口ショップ" => "Exit shop",
        "統計　直近の営業日" => "Recent days",
        "2台目を撤去" => "Remove second coaster",
        "神殿トロッコを撤去しますか？" => "Remove Temple Cart?",
        "2台目　既製コース　下取り 50%" => "Coaster 2   50% trade-in",
        "選択中" => "In use",
        "コースターに戻る" => "Back to coasters",
        "既製コース　下取り 50%" => "Prefabs   50% trade-in",
        "自作コース編集　評判 Lv6" => "Custom editor   Rep Lv6",
        "2台目　自作コース編集" => "Coaster 2   Custom editor",
        "2台目　評判 Lv6・1台目の完全自動化が必要" => {
            "Coaster 2 needs Lv6 and full automation"
        }
        "2台目　既製コース" => "Coaster 2   Prefabs",
        "管理に戻る" => "Back to management",
        "待ち時間が長くて疲れちゃった…" => "I am tired of waiting in line.",
        "案内が分かりにくくて迷っちゃった" => {
            "I got lost following the directions."
        }
        "1　謝罪" => "1  Apologize",
        "2　返金して謝罪" => "2  Refund and apologize",
        "3　説明" => "3  Explain",
        "春" => "Spring",
        "夏" => "Summer",
        "秋" => "Autumn",
        "冬" => "Winter",
        "開園前" => "Before opening",
        "閉園間近" => "Closing soon",
        "営業中" => "Open",
        "閉園" => "Closed",
        "管理" => "Management",
        "安め" => "Low",
        "高め" => "High",
        "標準" => "Standard",
        "石像" => "Statue",
        "松明" => "Torch",
        "旗" => "Flag",
        "植栽" => "Planting",
        "ベンチ" => "Bench",
        "看板" => "Sign",
        "ランタン" => "Lantern",
        "噴水" => "Fountain",
        "案内柱" => "Guide post",
        "小さなアーチ" => "Small arch",
        "パラソル" => "Parasol",
        "トピアリー" => "Topiary",
        "そり" => "Sled",
        "スキー立て" => "Ski rack",
        "ホロ看板" => "Holo sign",
        "案内ロボット" => "Guide robot",
        "ネオン柱" => "Neon post",
        "ロリポップ" => "Lollipop",
        "カップケーキ" => "Cupcake",
        "キャンディケーン" => "Candy cane",
        "グミドロップ" => "Gumdrop",
        "ジンジャーブレッド" => "Gingerbread",
        "アイスクリーム" => "Ice cream",
        "サボテン" => "Cactus",
        "指名手配看板" => "Wanted board",
        "遺跡" => "Ruins",
        "次のページ" => "Next page",
        "配置" => "Place",
        "移動" => "Move",
        "コピー" => "Duplicate",
        "色・サイズ変更" => "Recolor and resize",
        "赤" => "Red",
        "オレンジ" => "Orange",
        "黄" => "Yellow",
        "緑" => "Green",
        "青緑" => "Teal",
        "青" => "Blue",
        "紫" => "Purple",
        "桃" => "Pink",
        "白" => "White",
        "ブラウン" => "Brown",
        "ブラック" => "Black",
        "金" => "Gold",
        "装飾を選択" => "Choose decoration",
        "強化・テーマ" => "Upgrades and themes",
        "装飾に戻る" => "Back to decorations",
        "次の場所を選択" => "Select destination",
        "ここには配置できません" => "Cannot place here",
        "上限・コイン・テーマを確認" => "Check limit, coins and theme",
        "操作盤でゲートを開けて、テスト走行を完了します。" => {
            "Open the gate at the control panel to finish the test run."
        }
        "坂では Space を連打して巻き上げます。到着後は操作盤でゲートを開けます。" => {
            "Tap Space repeatedly on the lift. Open the gate at the panel when the train returns."
        }
        "まず T でテスト走行。坂では Space を連打してペダルをこぎます。WASD で移動できます。" => {
            "Press T for the test run. Tap Space repeatedly to pedal uphill. Walk with WASD."
        }
        "Z / X で料金を変更し、Enter で開園します。Tab で園内のデータを確認できます。" => {
            "Adjust fares with Z / X and open the park with Enter. Press Tab for park information."
        }
        "待ち列のグループに照準を合わせて E で号車を選びます。案内後、操作盤でゲートを開けます。" => {
            "Aim at a group and press E to assign a car. Open the gate at the control panel."
        }
        "乗車中です。全員が座って安全バーを下げるまで待ちます。" => {
            "Wait for everyone to sit down and lower their safety bars."
        }
        "全員乗車しました。操作盤でゲートを閉めます。" => {
            "Everyone is aboard. Close the gate at the panel."
        }
        "ロックされていない席があります。E でもう一度確認してください。" => {
            "A bar is unlocked. Check it again with E."
        }
        "シグナル完了。操作盤の発車ボタンを押します。" => {
            "Signal given. Press Dispatch at the panel."
        }
        "操作盤でシグナルを出してから発車します。" => {
            "Press Signal on the panel before dispatching."
        }
        "坂では Space を連打してペダルをこぎ、上まで巻き上げます。" => {
            "Keep tapping Space to pedal to the top."
        }
        "発車しました。坂では Space を連打します。C で先頭車両の視点に変更できます。" => {
            "Tap Space repeatedly on the lift. Press C for the front view."
        }
        "到着しました。操作盤でゲートを開けて降車を案内します。" => {
            "The train has arrived. Open the gate at the panel."
        }
        "降車中です。出口ショップのグッズと写真が売上になります。" => {
            "Guests are leaving. Souvenirs and ride photos add shop income."
        }
        "1回の運行が完了しました。閉園まで同じ流れで運行しましょう。" => {
            "One cycle complete. Repeat until closing time."
        }
        "閉園しました。売上や評判を確認し、Enter で管理画面へ進みます。" => {
            "Review sales and reputation. Press Enter to manage the park."
        }
        "料金・強化・スタッフ・装飾を管理できます。Enter で次の日へ進みます。" => {
            "Set fares, buy upgrades, manage staff and place decorations. Enter starts the next day."
        }
        "完了　Y" => "Finish   Y",
        "スキップ　Y" => "Skip   Y",
        "朝の園路" => "Morning Path",
        "遺跡の昼下がり" => "Ruins Afternoon",
        "夕方の観覧車" => "Evening Ferris Wheel",
        "音量 -" => "Volume -",
        "音量 +" => "Volume +",
        "ミュート中　M" => "Muted   M",
        "ミュート　M" => "Mute   M",
        "次の曲" => "Next track",
        "戻る" => "Back",
        "撤去" => "Remove",
        "回転" => "Rotate",
        "終了" => "Done",
        "ミュート" => "Mute",
        "連打" => "Mash!",
        "先頭視点" => "Front",
        "操作" => "Menu",
        "閉じる" => "Close",
        "土を足す" => "Raise",
        "下げる" => "Dig",
        "水辺" => "Water",
        "平らに" => "Flatten",
        "WASD 移動　Q/E 回転　Esc 終了" => "WASD move   Q/E rotate   Esc exit",
        "ここは変更できません" => "Cannot edit here",
        "エアタイムヒル" => "Airtime hill",
        "オーバーバンクドターン" => "Overbanked turn",
        "バーティカルループ" => "Vertical loop",
        "ハートラインロール" => "Heartline roll",
        "インメルマン" => "Immelmann",
        "ダイブループ" => "Dive loop",
        "コブラロール" => "Cobra roll",
        "バットウィング" => "Batwing",
        "ゼロGストール" => "Zero-G stall",
        "カットバック" => "Cutback",
        "マルチランチ" => "Multi-launch",
        "ダイブドロップ" => "Dive drop",
        "プレッツェルループ" => "Pretzel loop",
        "ハイドロリックランチ" => "Hydraulic launch",
        "スピニングカー" => "Spinning car",
        "インタロックループ" => "Interlocking loop",
        "スプラッシュダウン" => "Splashdown",
        _ => source,
    }
}

use crate::day::Day;
use bevy::prelude::*;
pub fn title(day: Res<Day>, mut window: Single<&mut Window>) {
    let title = if day.office.sound.english {
        "Ruins Explorer"
    } else {
        "遺跡探検トロッコ"
    };
    if window.title != title {
        window.title = title.into()
    }
}
#[test]
fn switch_language_without_changing_design() {
    let mut d = Day::default();
    d.phase = crate::day::Phase::Management;
    d.add_rep(1100., false);
    d.edit(crate::editor::Edit::Open);
    let e = d.editor.as_ref().unwrap();
    let ja = e.rows(false, d.coins, d.level());
    let en = e.rows(true, d.coins, d.level());
    assert_eq!(ja.len(), en.len());
    for ((a, x), (b, y)) in ja.iter().zip(&en) {
        assert_eq!(x.is_some(), y.is_some());
        assert!(!b.chars().any(|c| ('ぁ'..='龥').contains(&c)), "{a} / {b}")
    }
    for label in crate::parts::NAMES
        .iter()
        .copied()
        .chain(crate::elements::DEFS.iter().map(|v| v.name))
    {
        assert_ne!(text(true, label), label)
    }
}
