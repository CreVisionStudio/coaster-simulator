# Rust beta (branch: rust-beta)

main.gd の全コードを godot-rust (gdext) の GDExtension として Rust 側へ移行したベータ。
実行経路は Rust の `Main` クラス（`rust/src/main_class.rs` + `rust/src/methods_*.rs`）で、
`main.tscn` はスクリプトではなく `type="Main"` ノードを直接使う。main.gd は移行元として
参照用に残してあるだけで、実行経路には入っていない。

## 移行元について
- 最新 main の main.gd は 1,216,750 bytes で GitHub API 経由では取得できなかったため、
  ローカルに取得済みだった少し古い版（17,447行 / 522関数）を移行元とした。
  最新版との差分は未反映。再変換は `python3 tools/gd2rust.py main.gd rust/src`。

## 変換カバレッジ（機械変換）
- 関数: 593 / 593 を Rust メソッドとして生成（ユーザーが最新 main.gd から再生成した版が土台）
- `// GD:` 未変換コメント: 3,198 文 → 0 文（変換器 v2 + tools/fix_generated.py で解消）
  - 複数行文の結合、match アーム、三項演算子、Dictionary リテラル
    （crate::gd_dict）、ラムダ、and/or/not、is/as、await、$Node、
    range() ループ、Godot 値コンストラクタ、X.new() 等を変換
  - 15,861 文を変換、367 文は式文として出力（fallback。構文は Rust だが
    型付け・API 適合は未検証）

## 未変換・未検証事項
- `cargo check` 通過済み（2026-12-19、エラー0 / 警告多数）。型は `gd::V`
  （Variant ラッパー、rust/src/gd.rs）中心で、GDScript の動的セマンティクスを
  保ったまま型検査を通す形。実行時挙動・CI・実機は未検証。
- 複数行文字列（シェーダーソース）5 箇所は v1 変換時に本文が失われており、
  空の raw string プレースホルダになっている。再生成時は変換器 v2 が
  複数行文字列を保持する。
- 再変換: `python3 tools/gd2rust.py main.gd rust/src`（v2）。
  生成済みファイルへの再適用は `python3 tools/fix_generated.py rust/src`。
- デフォルト引数は落としている。呼び出し側の補完が必要な箇所がある。
- audit_overlap.gd / audit_path.gd は開発用ツールのため GDScript のまま。
- Android x86 / x86_64 はエミュレータ検証用に gdextension 側にも残してある。

## ビルド
```
cd rust && cargo build
```
生成されたライブラリを `coaster_rust.gdextension` のパスに合わせて配置する。

## 軽量化メモ
- disnana/GPT-6.3（starfall-rework）native/sim.rs の手法を参考にした:
  固定長配列・ヒープ確保なし・Copy な値型・f32 中心のシミュレーション核。
  本ベータではまず Cargo release プロファイル（opt-level=3 / fat LTO /
  codegen-units=1 / strip）を適用。`gd::V` の clone・Vec 確保が残るため、
  ホットパス（客・列・列車更新）の型付けと確保削減が次の段階。
- 追加適用（2026-12-19）: `gd::V::callm` の小引数呼び出しを固定長スタック
  バッファ化して Vec 確保を回避、`iter()` の事前容量確保、文字列インデックス
  の Vec<char> 確保回避、ホットな小メソッドへの #[inline]、release の
  debug/incremental 無効化。手法の参考のみでコードの転載はない。

## 青空問題の修正（2026-12-24）
- `_ready` の引数ループ閉じ括弧が変換で落ちており、引数なしの通常起動
  （Android含む）では `_ready` 本体が1回も実行されず、clear color の
  青空のままだった。`--shot` / `--autotest` では引数が1個あるため
  本体が1回実行されて見えなかった。
- 音声合成（`_synth_*` / `_wav_from_samples` / `_midi_hz`）を
  `rust/src/native.rs` の型付き実装に切り出した。Variant 経由の
  サンプル単位ループで release でも約10秒かかっていたのが約0.16秒に。
  再生成時は `tools/gd2rust.py` の `NATIVE_SKIP` で生成を止める。
- `gd::V` の高速パス: 数値・Vector 演算と比較を `Variant::evaluate`
  なしで処理、`callm` のメソッド名 StringName キャッシュと
  `has_method` 事前チェック撤去、添字アクセスの範囲チェック
  （範囲外 get のエンジン ERROR 連発を止める）、遅延イテレータ化。
- ジオメトリマージの頂点色ベイクを `gd::bake_vertex_colors` に
  ネイティブ化（else 脱落で二重実行＋上書きになっていた）。
  `for x in a + b` が `gd_range` 化されて0回しか回らなかった箇所
  （マージ除外の車両・ゲート、安全バー、乗客+行列）も修正し、
  `gd_range` 自体も非数値引数をそのまま反復するよう防御した。
- 変換器 `parse_source` が三重引用符（シェーダー）内の列0行で
  関数本体を打ち切っていたのを修正。ただし生成済みの
  `_build_grass_blades` / `_build_path_edges`（落ち葉部分）/
  `_build_tree_bases` はシェーダー代入の後ろが欠けたままで、
  草・落ち葉・木の根元リングは未復旧（復旧は配置判定の
  高速化とセットで別途）。
