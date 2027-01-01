# 人物の近距離LOD統合時の計測

比較元は main 9003a49 に計測コードだけを加えた c632ff6。
各版の tools/people.py で30体を再生成し、園内データは共通とした。

Linux x86_64、Xeon Platinum 8573C、CPU割当4コア相当、Vulkan Lavapipe。
1280×720、Low固定（3Dは486×273）、VSyncなし。
Cargo release の標準設定で比較し、配布用の thin LTO・codegen-units=1・strip は未適用。
起動は tools/startup.py でプロセス開始から園内とHUDの同時表示までを計測。
FPSは README の待機列コマンドで、5フレームの予熱後に100フレームを計測。
50フレーム目の後にコースを変更した。比較元、統合版の順に各1回。

| 指標 | 比較元 | 統合版 |
|---|---:|---:|
| 起動（秒） | 27.115 | 28.307 |
| 平均FPS | 9.121 | 8.801 |
| 1% low（FPS） | 2.138 | 2.175 |
| 最大フレーム時間（両方とも51枚目、ms） | 467.758 | 459.709 |
| 切替後5フレームの合計（ms） | 949.592 | 1084.031 |

100枚では1% lowが最も遅い1枚だけで決まる。切替後5枚の合計は増加した。
シェーダーキャッシュは消去していない。実機GPUの性能や再現性は未確認。

## パイプライン作成とコース切替の最適化

比較元は main の ad174b4。上記と同じ Linux、Vulkan Lavapipe、1280×720、
標準の Cargo release 設定を使用した。配布用の thin LTO、codegen-units=1、
strip は未適用。ビルドと計測は別々に実施した。両版とも修正後の
tools/startup.py でチュートリアルや照準を除外し、HUDと園内が見えるまでを測った。
参考値は各条件1回ずつ。変更後、比較元の順で、キャッシュは消去していない。

| 指標 | ad174b4 | 変更後 |
|---|---:|---:|
| High 起動（秒） | 24.789 | 20.467 |
| Low 起動（秒） | 22.780 | 18.217 |
| Low 平均FPS | 9.312 | 9.558 |
| Low 1% low（FPS） | 2.449 | 4.614 |
| Low 最長フレーム（ms） | 408.407 | 216.745 |
| Low 切替後の5フレーム合計（ms） | 934.974 | 609.598 |

待機列の100フレーム中、50枚目の直後に既成コース1から2へ切り替えた。
切替後5枚の実測値（ms）は変更前が408.407、9.722、295.000、101.919、119.926、
変更後が101.010、99.971、216.745、86.884、104.988。1% low は最遅の1枚で決まる。
Highの駅舎画像は921,600画素中2画素にRGB差があった。最大差は10/255。
全シーンの画質や実機でのフレームレートは未検証。

### 計測と解釈

- 起動は専用の1280×720 X11画面で
  `COASTER_QUALITY=high python3 tools/startup.py /path/to/coaster-operator /tmp/high.png`
  を実行。Lowも同様。FPS計測は README の待機列コマンドを使用。
- 変更後は `COASTER_PROFILE=1` で描画直前の待ち時間と園内データ処理時間を表示する。
  High起動時の PIPELINE_WAIT は合計約1.28秒。並行して進んだ作業やドライバー内部の
  処理は含まず、起動短縮分すべてをシェーダー処理に帰属できない。
- コース2の PARK total は約8.45ms。先読み済みデータからメッシュを登録するまでの値で、
  先読み、走行レールの生成、GPU転送や表示は含まない。先読み前に切り替えると待ちが発生する。
- 既成コースの静的メッシュは最大5コース分保持する。初回に残りのファイルを読み込むため、
  発売前には実機で起動時のメモリピーク、全コース訪問後のGPUメモリ、連続切替を確認する。

### 85e6ac8 からの園内テクスチャ共有とコース先読み

Linux、Vulkan llvmpipe、Xvfb 1280×720、High固定、COASTER_COMPAT=1、
COASTER_PROFILE=1。両版ともローカル release（LTOなし、標準codegen-units）。
Windows Intel UHD の結果ではない。

- tools/startup.py で園内とHUDが表示されるまでを各3回計測。
  旧 28.900 / 24.735 / 23.980 秒、新 23.771 / 20.576 / 25.525 秒。
  中央値 24.735 → 23.771 秒。直前の画面を誤検出した 0.042 秒は除外し、
  別の空のX画面で再測定。最初の画像比較ではRGB差は1画素、最大5/255。
- CHECK_QUEUE=1、COASTER_BENCH=100、COASTER_BENCH_SWITCH=1、
  COASTER_FRAME_LOG=1、COASTER_SHOTを指定して各1回。平均 0.859 → 0.912 FPS、
  1% low 0.610 → 0.577 FPS。50フレーム後にコース1から2へ切り替え、
  51〜55フレームの合計 5287 → 5340 ms。park2.bin の PARK total は
  6.009 → 2.723 ms。復元の一部は先読みに移動。初期コースは起動時に
  読み込むので park1.bin の PARK total 単体は比較不可。
- メッシュ登録処理の短縮は確認できたが、画面上の停止時間の短縮は未確認。
  先読みした頂点配列と最大5組のレールの保持には追加メモリを使う。

## 駅と植生の形状復元・材質の再変換

Godot 4.8 の開始地点と同じ位置 (-8, 4.82, 5.6)、垂直画角72°で比較。
石畳の表面は厚さ3cm、24m幅に19.2回繰り返す。屋根は2.2m単位。
床と安全線、天井、園路の画面を別々に確認した。

Linux、Vulkan llvmpipe（CPU描画）、1280×720、high、COASTER_COMPAT=1。
ローカル release は LTO 無効、コード生成の並列数は既定。初回表示は
tools/startup.py で HUD と園内が揃うまで。別起動で5フレームを除外後、
30フレームのうち15枚目でコース1から2に変更。各1回のため
1% low は最も遅い1枚に相当し、ユーザーの Intel UHD の値は未測定。

| 段階 | 初回表示 秒 | 平均 FPS | 1% low FPS |
|---|---:|---:|---:|
| 形状復元前 ff66ed3 |24.064|1.050|0.739|
| 形状復元後 18ef6d8 |36.173|0.458|0.335|
| 材質変更前 57e1851 |32.875|0.431|0.260|
| 材質変更後 |33.386|0.423|0.347|

形状の欠落を解消するために元の三角形を戻した分、CPU描画は重くなった。
材質変更の前後で、コース2のデータ展開とメッシュ登録は0.850msと1.725ms。
この時間にGPU描画と表示待ちは含まれない。

### ゲーム進行を120Hzに統合

同条件で材質変更後の be7d880 と比較。初回表示33.303秒、平均0.529 FPS、
1% low 0.439 FPS。コース2の展開・登録は4.220ms。試行ごとのばらつきがあり、
ゲームループの変更で描画が高速化したとは判断できない。
初期画面のPNGは変更前後でバイト単位で一致し、走行中の先頭視点も確認した。

src/game.rs の OperationsPlugin はウィンドウなしで検査可能。
入力はフレームごとに受け取り、運行・来園客・経営は1/120秒単位で進める。
時間の入力は Bevy の仮想時間なので、長時間停止時の上限は従来どおり。
実時間12秒相当のテストでは、4msごとの更新と7、13、30、200msの繰り返しで
2台の位置と速さ、営業経過時間、来園者数、所持金の一致を検査する。

### 標準コースの共通材質

park1.bin にある完全一致の材質レコードを park2〜5.bin から参照。
5ファイルの合計は283,600,881 → 65,496,177バイト。参照を元に戻すと
5ファイルすべてで元データと一致。コース3から起動するテストも実施。
古いCV03の読み取りは維持。新しいデータは同じビルドの5ファイルをセットで配布する。

同条件の a916c20 と比較して初回表示は33.303 → 31.582秒、
平均0.529 → 0.515 FPS、1% low 0.439 → 0.340 FPS。
コース2展開・登録4.220 → 5.660ms。開始画面のPNGは完全一致。
データ容量を削減できたが、切り替えや描画の高速化は確認できていない。

### レールの区間描画とバックグラウンド生成

32a178e と比較。上と同じ Linux CPU描画、1280×720、high、互換モード、
ローカル release。レールは68区間（約16m）単位にまとめ、各区間の端で
同じ断面を共有する。開始視点の視錐台と境界ボックスで判定した場合、
標準コース1のレール42,640三角形中37,200が描画候補。影のパスは別。
未選択の標準コースは走行データとレールを非同期で生成する分、先読み用の
メモリが必要。テーマが違えば色付きメッシュは作り直す。

| 計測 | 変更前 | 変更後 |
|---|---:|---:|
| 初回表示（秒、各1回） |30.205|30.915|
| 平均 FPS（変更前から実行） |0.537|0.498|
| 1% low FPS |0.365|0.334|
| 平均 FPS（変更後から実行） |0.516|0.534|
| 1% low FPS |0.373|0.415|
| 切替直後3フレーム中の最長時間（秒、順方向） |2.740|2.560|
| 同、逆方向 |2.681|2.412|

描画なしでも別途測定。両版の switching_presets テストの一時コピーで
3から2への初切替直前に120ms待ち、app.update() のみを Instant で計時。
各15プロセスの中央値は4.864 → 2.738ms。先読み済みのCPU処理に限る。
画面全体のFPSと起動時間の改善は確認できない。駅・乗車視点を目視比較し、
全標準コースで断面の位置、法線、色が隣接区間と完全一致することを検査。

### 固定物の空間分割

b771b0d と比較。前節と同条件（Linux llvmpipe、1280×720、high、
互換モード、ローカル release、5枚除外後30枚、15枚目で1→2）。
初回表示は別プロセス。2回目は実行順を逆転し、ログのチャンク数を
分割後の値に修正して再ビルドした。

| 計測 | 変更前 | 変更後 |
|---|---:|---:|
| 初回表示 秒 |28.377 / 24.632|25.565 / 28.240|
| 平均 FPS |0.556 / 0.541|0.568 / 0.541|
| 1% low FPS |0.303 / 0.341|0.448 / 0.397|
| 切替直後3枚の最長時間 秒 |3.295 / 2.929|2.233 / 2.328|

駅の視錐台と固定物の境界ボックスで判定した三角形は1,147,893から
1,004,439へ減少。距離制限・影の描画はこの集計に含めない。
固定物の描画単位は1,374から1,713に増えた。園内の三角形数は3,453,650で不変。
1回目のスクリーンショット比較でRGB値の異なる画素は駅50、園路2。
短い試行で1% lowは最長フレーム1枚に依存する。実機での改善や
起動時間の短縮は未確認。

### 反射光と材質の共有

e4b51dc と比較。Linux llvmpipe、1280×720、high、互換モード、
ローカル release（LTO 無効）。各1回。tools/startup.py で初回表示を測定。
別起動で5枚除外後30枚、15枚目でコース1から2に変更。

| 指標 | 変更前 | 変更後 |
|---|---:|---:|
| 初回表示 秒 |30.750|26.828|
| 平均 FPS |0.577|0.577|
| 1% low FPS |0.442|0.408|
| 切替直後3枚の最長時間 秒 |2.263|2.448|
| 装飾編集のピークRSS KiB |2847672|2275252|
| 2台目営業のピークRSS KiB |3009704|2575092|
| 装飾ライブラリ読み込み ms |1415|452|
| 2台目の駅舎読み込み ms |646|299|

CHECK_DECOR と CHECK_TEMPLE_RUN を個別プロセスで撮影し、Linux の
ru_maxrss と COASTER_PROFILE の PARK total を記録。RSS はソフトウェア描画を
含むプロセス全体の値で、GPU専用メモリの削減量ではない。1% low は最長の1枚。
起動時間の短縮やカクつき軽減が安定して得られるかは未確認。

CHECK_TEMPLE_RUN と CHECK_TEMPLE_PREFAB の併用で旧版はコース4の
CV04 ヘッダーで停止。修正後は選択画面まで表示。全5コースについて
両駅での画像ハンドルの一致と接線の有無を自動検査した。

### 経営画面での既製コース購入

4592a7b に同じ購入計測処理を追加した版と比較。Linux llvmpipe、
1280×720、high、互換モード、ローカル release（LTO 無効）。
COASTER_SHOT を指定し、CHECK_PURCHASE=1、COASTER_BENCH=30、
COASTER_BENCH_SWITCH=1、COASTER_FRAME_LOG=1、COASTER_PROFILE=1 で計測。
経営画面の既製コース一覧で5枚除外後15枚目に replace_track(2) を実行。
通常の営業中にレベルを直接変更する過去の試験とは条件が異なる。

| 指標 | 変更前 | 変更後 |
|---|---:|---:|
| 起動から園内とHUD表示まで 秒（別起動） |36.071|32.086|
| 平均 FPS |0.268|0.308|
| 1% low FPS |0.217|0.267|
| 購入直後3フレームの最長時間 秒 |4.602|3.483|
| 初回購入の更新処理 ms（描画なし、中央値） |0.888|0.251|
| Lv1へ戻す更新処理 ms（同） |1.280|0.213|
| Lv2を再購入する更新処理 ms（同） |1.081|0.215|
| 購入前20回の最長更新処理 ms（同） |1.546|1.733|

描画なしの比較では MinimalPlugins と change_track で初回更新後、
10ms 間隔で20回更新し、購入ごとに app.update() を計時。各15プロセス。
計測対象の一部を購入前に移したため、一覧で先読み中の処理量は増える。
実画面は各1回で、1% low は最長1枚に依存。起動時間の差の原因は未特定。
Intel UHD での効果は未測定。開始地点と、通常のセーブを書き込まない
CHECK_PURCHASE=1 と COASTER_SHOT の撮影で Lv2 の購入後表示を確認。

### Save protection and ride endurance
Local Linux llvmpipe, high 1280×720, compatibility mode, release optimizations
without thin LTO, 5 warmup frames + 30 frames including a course purchase.
One run each, insufficient to infer acceleration or predict Intel UHD performance.

| build | first park + HUD (s) | FPS | 1% low | longest frame (ms) |
|---|---:|---:|---:|---:|
|63bd634|30.795|0.296|0.200|4991.815|
|save protection|26.705|0.297|0.264|3792.476|

The five one-hour rides are simulated physics time in unit tests. They do
not measure long-running GPU memory use or OS stability.

### Skybox and HUD
Same local protocol as above. The previous save-protection run is the baseline.
The bake now omits the solid cloud mesh (7,630,308 → 7,600,068 triangles).
The sky uses a 256×256×6 RGBA8 cubemap, generated asynchronously.

| build | first park + HUD (s) | FPS | 1% low | longest frame (ms) |
|---|---:|---:|---:|---:|
|983bc25|26.705|0.297|0.264|3792.476|
|skybox + HUD|28.165|0.302|0.234|4279.518|

Startup and the slowest frame regressed in this single sample. No speedup
claim. A 30-frame 1% low is effectively a single worst frame.

### Startup and switch instrumentation
Same high 1280×720 llvmpipe compatibility run, 5 warmup + 30 measured
updates with frame logging. One run per build. Purchase after sample 15.
The baseline switch window was computed from FRAME 16–25.

| build | first park + HUD (s) | FPS | 1% low | first / peak of next 10 updates (ms) |
|---|---:|---:|---:|---:|
|92630b8|31.742|0.319|0.235|3417.644 / 3417.644|
|instrumented|26.448|0.314|0.262|3039.679 / 3817.430|

Identical startup PNGs (SHA-256). The instrumented reveal request was
23.099 s, earlier than visible content. The peak interval after purchase
rose despite a shorter first interval. These samples do not establish a
performance improvement. See README for longer Windows measurements.

### Packed vertex streams and compacted spatial batches
Linux llvmpipe, compatibility high 1280×720, release without thin LTO,
same 5+30 purchase run as above. Opening image checked on screen.
The denser grid experiment reduced station candidates by only 4,888 and
added 109 batches, so the original grid remains in use.

| build | first HUD + park (s) | FPS | 1% low | purchase peak (ms) |
|---|---:|---:|---:|---:|
|796fce4|26.448|0.314|0.262|3817.430|
|packed streams|25.990|0.326|0.228|3353.223|

The new build retained 1,707 park batches and 3,424,670 triangles.
37 of 921,600 opening pixels differed from 796fce4. A repeat capture
matched the earlier 92630b8 image byte for byte. Variation remains.
In separate alternating launches stopped at the park load log, median
park total on CPU 2 alone (taskset, five each) was 882 → 645 ms.
Unpinned runs (three each) gave 849 → 1630 ms. These conflicting results
and the slower worst frame do not establish a general speedup.

### Course editor marker reuse
CHECK_EDITOR=1, high 1280×720, Linux llvmpipe compatibility, local
release without thin LTO, 5 warmup + 12 measured stationary updates.

| build | average FPS | 1% low | max interval (ms) |
|---|---:|---:|---:|
|79cbacc|0.471|0.425|2352.227|
|marker reuse|0.481|0.437|2286.999|

One pixel differed by one code value in red and green. The static run
does not measure dragging speed. The ECS test exercised 1,000 point moves
and 100 removal/recreation cycles with one marker mesh and two materials.
A separate test switched warm presets 100 times with constant asset counts.
These checks do not measure GPU residency or prove absence of leaks.

### Rebuilding both running rails during edits

Run `cargo test --release --bin coaster-operator repeated_editor_moves -- --ignored --nocapture`.
400 changes to the third point of preset 3, cycling all seven paint schemes.
Only sections() is timed. Plan baking, asset upload, hashing and rendering
are outside that interval. Linux local release without thin LTO, pinned to
CPU 2, alternating order AB BA AB BA AB.

| build | totals per 400 changes (ms) | median (ms) |
|---|---|---:|
|58095b3|407.02, 440.04, 364.66, 359.87, 388.98|388.98|
|shared frames and topology|305.65, 324.11, 348.59, 309.89, 309.12|309.89|

All ten vertex and index stream digests matched
`22c3c2e13f415e54f1367b73fc5e48729e3ecc765c410358298bfc1731a16491`.
Median CPU time fell by 20.3% for this operation. Separate static editor
check under the previous protocol (12 measured frames) gave 0.481 → 0.475
FPS, 1% low 0.437 → 0.411, no demonstrated FPS gain. The startup captures
differed by 714 pixels, concentrated along station edges. This is not an
end-to-end timing of user input to display.

### Conditional black-screen readback
Linux llvmpipe 1280×720 High, compatibility mode, COASTER_DIAGNOSTICS=1,
local release without thin LTO, one startup capture and 5+63 timed updates.
Both frame-8 targets had 921,600 non-black pixels each and were nonuniform.

| build | first HUD + park (s) | FPS | 1% low | readback images |
|---|---:|---:|---:|---:|
|3c880ae|31.083|0.321|0.226|4|
|conditional retry|31.969|0.290|0.207|2|

Frame 60 skipped both readbacks, avoiding 7,372,800 bytes of RGBA/BGRA
pixel data for these dimensions. Startup images differed by 38 pixels.
The timing sample worsened. It does not demonstrate faster startup or FPS.
The skipped work occurs after window reveal. Windows UHD still needs hardware testing.

### Distribution notice audit

Same local Linux release executable (identical SHA-256) before and after
packaging. High 1280×720 llvmpipe compatibility, 5+12 updates. From the
working tree: first HUD + park 30.433 s, average 0.328 FPS, low 0.304.
From the staged desktop directory: 36.002 s, average 0.186 FPS, low 0.144.
Both startup images showed the park and controls. These timings vary
substantially even without gameplay code changes. The ZIP contained all
32 expected documents with identical bytes. This checks distribution of
recorded asset notices, not legal clearance of all dependencies.

### Restraint lamp parity

Rebake the data using prepare.sh. CHECK_QUEUE=1 CHECK_BOARDING=1 CHECK_CAR=1
with COASTER_SHOT shows red before checking. Add CHECK_LAMPS=1 to see
green for seat 0, amber for the loose second restraint and red behind.
This test view reached the reveal timeout once but the resulting image
showed the scene and UI. Verified 12 primary and 8 temple lamp identifiers
in the export. The duplicate train uses its existing shared closure state.

Local Linux release without thin LTO, llvmpipe compatibility High 1280×720,
five warmup + 12 measured updates with the same boarded view, one run each.

| build | average FPS | 1% low | max interval (ms) |
|---|---:|---:|---:|
|fc7ce92|0.195|0.180|5553.733|
|individual lamps|0.205|0.168|5957.929|

The park retained 3,424,670 triangles. Six additional batches separate the
paired indicators. The times do not establish an FPS improvement.

### Archive data verification
Before (3219053) and staged Linux desktop build: same executable SHA-256,
same boarding protocol as above, identical 1280×720 screenshots.
Average 0.205 → 0.205 FPS, 1% low 0.168 → 0.147 FPS. This packaging-only
change does not alter the game loop. The local ZIP matched 80 runtime files.
Run `python tools/check_data.py PATH` with the matching bevy/data directory
to check a desktop distribution ZIP or the signed APK. Unwrap any outer
GitHub Actions artifact ZIP first.

### Concurrent save protection
Local Linux llvmpipe compatibility, high 1280×720, release without thin LTO.
Single startup and 5+12 stationary samples. Before (c98bfe7) 30.433 s,
0.345 FPS, 0.334 low. After 27.401 s, 0.317 FPS, 0.275 low.
The screenshot harness bypasses save access. These runs do not measure
lock overhead. In a separate ordinary launch another process held the
lock in an isolated profile. The game reported Busy. No performance claim.

### Desktop benchmark command verification

Linux, Vulkan llvmpipe (Mesa 25.0.7), compatibility mode, high, 1280×720,
local release without thin LTO. One shortened run per scene with 5 warm-up
and 12 measured frames. Baseline 9a837b7 used separate invocations.

| Scene | Invocation | FPS | 1% low | Worst frame (ms) |
|---|---|---:|---:|---:|
| Ride | separate | 0.324 | 0.288 | 3467.706 |
| Ride | --benchmark | 0.343 | 0.305 | 3275.551 |
| Purchase | separate | 0.317 | 0.285 | 3513.608 |
| Purchase | --benchmark | 0.335 | 0.306 | 3264.683 |

The six-frame switch window peaked at 3352.733 and 3264.683 ms respectively.
Both scenes rendered with their HUD and the benchmark left the test save
directory empty. These short software-rendered samples verify reporting only.
They cannot establish a speedup or predict Intel UHD performance. Window reveal
is a request timestamp. Time the first visible game frame separately.

### Decoration rotation unit

Same local software-rendered configuration and short sample length as above,
CHECK_DECOR, alternating order A B B A. A is 41e8253, B restores the missing
unit using supported glyphs. Average FPS / 1% low were A 0.186 / 0.123,
B 0.171 / 0.077, B 0.186 / 0.104, A 0.270 / 0.108. Both B samples were
slower than their paired baselines. The wide spread on this shared CPU and
12-frame samples leave the performance impact unresolved. Recheck the
decoration panel on target GPUs before release.

### Course editor pointer bounds

CHECK_EDITOR, static high 1280×720 Linux llvmpipe compatibility, local release
without thin LTO, 5 warmup + 12 frames each. Before (0f78107) 0.469 FPS,
0.427 low, 2342.592 ms worst. After 0.477 FPS, 0.421 low, 2374.430 ms worst.
No speedup established. Both captures show the course and side panel.
Pointer boundary behavior was unit tested, not exercised on a touch device.

### Station paving at grazing angles

Linux Vulkan llvmpipe compatibility, high 1280×720, local release without
thin LTO. Separate opening captures and 5 warm-up + 12 static frame samples.
A = 32a54a6. Trial 4× used mapped color maps ≥1024 on the longer edge.
B = 2× for mapped color maps ≥2048 with mip levels. Linear data maps unchanged.

| order | first park + HUD s | FPS | 1% low | worst ms |
|---|---:|---:|---:|---:|
| A |31.587|0.346|0.328|3044.433|
| trial 4× |27.061|0.305|0.215|4660.866|
| B |29.227|0.327|0.307|3252.781|
| B | — |0.312|0.266|3759.245|
| A | — |0.321|0.280|3567.485|

The station opening crop (530×160 at 420,540) showed clearer stone edges
and surface texture with B. Both B samples ran slower than paired A samples.
This is a visual tradeoff. Recheck GPU cost and motion shimmer in final QA.

### Clear weather visibility and sky reflections

Linux llvmpipe compatibility, high 1280×720, local release without thin LTO,
5 warm-up + 12 frames each. Before a9167f1, then revised clear visibility
and direction-based reflection gradient. Captures checked at both positions.

| View | FPS before / after | 1% low before / after | max ms before / after |
|---|---:|---:|---:|
| CHECK_CANOPY |0.612 / 0.623|0.477 / 0.549|2096.152 / 1822.062|
| Opening |0.327 / 0.326|0.307 / 0.288|3252.781 / 3471.134|

Separate first visible opening HUD + park: 29.227 / 28.693 seconds.
Short samples show mixed results. No performance improvement established.
Cloudy and rainy fog distances were regression-tested numerically.

### Restraint lens shading

Linux llvmpipe, high 1280×720 compatibility, local release without thin LTO,
CHECK_QUEUE + CHECK_BOARDING + CHECK_CAR, warm-up 5 and 12 static frames.
Before 09b384e: 0.245 FPS, 0.222 low, 4497.073 ms worst. Shared lens ramp:
0.240 FPS, 0.229 low, 4363.693 ms worst. Mixed short samples, no speedup
claim. Inspected red before and after, then CHECK_LAMPS with orange and
green adjacent and red behind. One 32×1 RGBA texture shared by all lamps.

### Head atlas and lip mask

Linux llvmpipe compatibility, high 1280×720, local release without thin LTO,
5 warm-up + 12 sampled frames. Before dacd551 and after repacking all rigs.
The entire people directory stayed the same size. Compared front portraits
of both groups, checked both sets of profiles and full outfits, then the
boarding view. The horizontal streak beyond the mouth corners disappeared.

| View | FPS before / after | 1% low before / after | max ms before / after |
|---|---:|---:|---:|
| CHECK_PORTRAITS=0 |1.115 / 1.188|0.968 / 1.141|1032.644 / 876.512|
| CHECK_QUEUE + CHECK_BOARDING + CHECK_CAR |0.240 / 0.243|0.229 / 0.209|4363.693 / 4789.078|

Boarding baseline reused from the restraint check. Worst interval increased
in this short sample. No general performance gain established.

### Hair roots and eye socket shading

Linux llvmpipe compatibility, local release without thin LTO, high 1280×720,
5 warm-up + 12 samples. Reused 3325525 measurements. All 30 portraits and
the boarded car were inspected. The first trial had repetitive strands at
the hairline. The revision varies length and density in the baked texture.
No extra maps or geometry. People directory size unchanged (269478428 bytes).

| Scene | FPS before / after | 1% low before / after | max ms before / after |
|---|---:|---:|---:|
| CHECK_PORTRAITS=0 |1.188 / 1.106|1.141 / 0.935|876.512 / 1069.434|
| CHECK_QUEUE + CHECK_BOARDING + CHECK_CAR |0.243 / 0.247|0.209 / 0.224|4789.078 / 4469.289|

Portrait timings worsened while the boarding sample improved slightly.
Short CPU-rendered samples do not establish a performance gain.

### Palm leaflet curvature

Linux llvmpipe compatibility, local release without thin LTO, high 1280×720,
CHECK_RIDE, 5 warm-up + 12 measured frames. A = 8af45af. B = wider trial.
C = final narrower, staggered blades. Only the matching packed palm texture
record was regenerated locally with the exporter. Same byte count and
3,424,670 park triangles. Compared the front seat and a 490×320 crop at
790,366. The tapered leaflets leave visible gaps between the curved tips.

| Run order | FPS | 1% low | worst ms |
|---|---:|---:|---:|
| A |0.300|0.263|3808.028|
| B |0.250|0.227|4412.787|
| B |0.242|0.210|4759.190|
| A |0.318|0.290|3445.512|
| C |0.320|0.284|3521.912|
| C |0.305|0.247|4056.739|
| A |0.325|0.260|3843.479|

The wider trial was slower in both comparisons. Final timing overlaps
the baseline range, with a slower worst frame. No speedup established.

### Conifer branch cutouts

Local release without thin LTO, high 1280×720, llvmpipe compatibility,
CHECK_QUEUE + CHECK_WALK. 5 warmup and 12 sampled frames per run. Viewed
the station and compared the three trees at crop 378×263+530+110. The
revised mask separates more branch tips, though overlapping boughs still
look flat. Only the matching packed pine texture record was regenerated
locally. All versions retain 1,707 park batches and 3,424,670 triangles.

| Version | FPS | 1% low | worst ms |
|---|---:|---:|---:|
| b95b749 |0.410|0.338|2958.381|
| First cutout |0.307|0.242|4124.323|
| Revised cutout |0.421|0.349|2867.444|

Single short samples on a shared CPU do not establish a speedup.

### Broadleaf cluster lighting

Local release without thin LTO, Linux llvmpipe compatibility, high 1280×720,
5 warm-up + 12 sampled frames. Baseline 3ff7d35 (station view reused).
Regenerated only the matching packed leafcard record locally. Source alpha
coverage stayed at 48.84% at the cutout threshold. Inspected both views
and compared the front-seat tree crop at 300×330+145+60. The outside of
each cluster catches light while the dense interior is darker.

| Scene | FPS before / after | 1% low before / after | max ms before / after |
|---|---:|---:|---:|
| CHECK_RIDE |0.319 / 0.325|0.266 / 0.274|3764.239 / 3651.642|
| CHECK_QUEUE + CHECK_WALK |0.421 / 0.450|0.349 / 0.404|2867.444 / 2473.388|

Single short runs on a shared CPU are insufficient to establish a speedup.

### Android extraction recovery

Linux filesystem harness using the Android build manifest and installation
function with ordinary files as sources. 81 local assets (1,112,178,099
bytes, including the extra local track.txt). All 80 required assets present.
First install 7.806 s, unchanged pass 1.835 ms (zero files copied), repair
after truncating people/0.skin 27.253 ms (one copied). This does not measure
APK decompression or device storage. Same-size corruption after successful
installation is not scanned on warm starts.

Desktop regression only: local release without thin LTO, Linux llvmpipe
compatibility, high 1280×720, 5+12 stationary frames. Before e19ba20 and
after: visible HUD + park 32.362 / 27.957 s, FPS 0.333 / 0.343, 1% low
0.281 / 0.316. Both screens checked. The Android path is disabled here,
so these differences are not evidence of an optimization.

### Editor menu height on short windows

Linux Vulkan llvmpipe, compatibility, high, local release without thin LTO,
CHECK_EDITOR resized to 960×540, 5 warmup + 12 frames per run.
Order was baseline / patched / patched / baseline.

| Build | Window reveal (s) | Ready | FPS | 1% low |
|---|---:|---|---:|---:|
| ebf208c | 36.62 | yes | 0.467 | 0.392 |
| responsive menu | 29.79 | yes | 0.406 | 0.327 |
| responsive menu | 37.22 | no | 0.588 | 0.503 |
| ebf208c | 28.92 | yes | 0.483 | 0.320 |

The second patched reveal hit the fallback before readiness. Reveal is not
time to playable. The short runs reverse direction and establish no speedup.
At 960×540 the original panel cut off the test ride row and hid confirm and
cancel. Captures at 854×480, 960×540 and 1280×720 show all three after the fix.

### Startup render progress and visibility guard

Linux llvmpipe, high compatibility mode, local release without thin LTO,
960×540 CHECK_EDITOR, 5 warmup + 12 frames. Excluded an initial baseline
that overlapped compilation. Runs in execution order:

| Build | Window reveal (s) | FPS | 1% low |
|---|---:|---:|---:|
| guarded | 25.87 | 0.642 | 0.606 |
| 410a3e9 | 25.36 | 0.538 | 0.371 |
| 410a3e9 | 28.40 | 0.652 | 0.616 |
| guarded | 25.10 | 0.641 | 0.581 |

All four reported ready. The first guarded run reported 33 pending pipelines
after render frame one and zero after frame two. These timestamps include
rendering and scheduling, not just compilation. The 10 s fallback now
requires two completed render iterations, with a 20 s escape if fewer
complete (checked on Update, not a watchdog for a blocked driver).
Timeout paths tested in isolation. No demonstrated speedup or Windows GPU
validation. The 960×540 editor capture showed the scene and complete menu.

### Ride resource sampling

COASTER_BENCH now records BENCH_RESOURCES at warmup end, at intervals
of ceil(frames/10), and at the end. Counts are main-world live entities
and asset entries, not GPU allocations. Normal play skips this system.

Linux llvmpipe Vulkan compatibility, high, 960×540 CHECK_RIDE, local release
without thin LTO, 5 warmup + 100 measured frames. External /proc VmRSS
sampled every two seconds. Range below starts at sample 45 (~88 seconds).

| Build | Reveal s | FPS | 1% low | Max ms | Late RSS KiB |
|---|---:|---:|---:|---:|---:|
| 567f828 | 28.33 | 0.494 | 0.241 | 4143.6 | 2225488–2231548 |
| sampled | 31.42 | 0.472 | 0.302 | 3315.8 | 2225592–2231676 |

All 11 samples showed 2022 meshes, 167 materials and 114 images.
Entities dropped from 4028 to 4027 at sample 70. No sustained RSS growth
observed during these runs. One run each cannot establish performance
impact or stability over hours. A separate ride capture showed track,
trees, sky and tutorial, with visible aliasing on the right palm fronds.

### Palm leaflet grouping

Linux llvmpipe Vulkan compatibility, high, 960×540 CHECK_RIDE, local
release without thin LTO. 5 warmup and 12 measured frames per run.
Regenerated the matching palm material in the local park pack using the
production packing function. All runs used 3,424,670 park triangles and
30,896 vehicle triangles. The card resolution remains 512×512.

| Atlas | Reveal s | FPS | 1% low |
|---|---:|---:|---:|
| 0250a38 | 28.39 | 0.441 | 0.364 |
| First grouping trial | 22.09 | 0.465 | 0.435 |
| Final | 23.15 | 0.422 | 0.319 |
| Final | 25.19 | 0.465 | 0.410 |
| 0250a38 | 21.52 | 0.467 | 0.425 |

The right foreground frond shows fewer regularly spaced gaps at the
leaflet bases in the ride capture. Fine edges still alias against the sky.
Both final runs had lower FPS than their paired controls. At this sample
size the low represents one frame. No speedup established.

### Multisampled foliage edges

Linux Vulkan llvmpipe compatibility, 960×540 CHECK_RIDE high, local
release without thin LTO, warmup 5 + 12 measured frames in each run.

| Build | Reveal s | FPS | 1% low |
|---|---:|---:|---:|
| fbec8d0 | 28.17 | 0.430 | 0.346 |
| Coverage | 23.25 | 0.472 | 0.405 |
| Coverage | 23.40 | 0.457 | 0.414 |
| fbec8d0 | 20.99 | 0.454 | 0.364 |

At High, the foreground palm shows partial coverage between the smaller
blades. Fine stippling remains at the tips against the sky. A separate
Balanced capture retained visible foliage without MSAA. A Bevy system
test covers newly loaded assets and MSAA off/on transitions. The High
render log showed 32 pending pipelines after the first render vs 31 before.
These short CPU-rendered runs cannot establish hardware speedup or
temporal stability.

### Backup rotation and recovery

Linux local release without thin LTO. The existing interrupted-save test
ran in a fresh process 31 times per build after one warmup. Wall times
include process startup, multiple writes, corruption and recovery, and
cleanup. They do not measure a single save.

| Build | Median ms | P95 ms |
|---|---:|---:|
| 1050682 | 13.33 | 20.02 |
| Archive + directory sync | 17.83 | 31.45 |

The additional protection costs time in this test. A separate regression
test blocks the archive destination, verifies both slots byte-for-byte,
then retries successfully for truncated and future-format backups.
This does not simulate a physical power failure.

960×540 CHECK_RIDE high Vulkan llvmpipe compatibility, 5 warmup + 12 frames
each, 1050682 vs patched. Reveal 29.79 → 24.58 s, FPS 0.442 → 0.447,
1% low 0.390 → 0.392. The ride capture showed track, foliage and HUD.
This mode bypasses saves and only checks rendering for regressions.

### Desktop ZIP launch files

Local Linux release without thin LTO. The 468,029,739-byte ZIP passed
notice, executable, launcher, execute-bit and 80 runtime file checks.
The temporary staging tree used symlinks instead of copies to save disk
space. Python ZIP creation followed the links and archived actual bytes.
Windows launcher and binary negative tests used fixture executables.
CI passes the real release binary to the checker on both desktop platforms.

CHECK_RIDE 960×540 high, llvmpipe Vulkan compatibility, 5 warmup + 12 frames.
Before/after reveal 33.78/24.53 s, average FPS 0.420/0.463 and 1% low
0.335/0.435. The captured scene showed sky, foliage, track and tutorial.
Only packaging changed. The differences are not evidence of runtime gains.

### Stream the CV03 park during startup

Linux Vulkan llvmpipe, high compatibility mode, local release without
thin LTO, COASTER_PROFILE enabled. Sampled /proc/PID/status VmRSS at
roughly 10 ms plus polling overhead from process launch up to the first
SURFACES line at 1280×720. Two separate launches per build.

| Build | Sampled peak RSS KiB | park.bin total ms |
|---|---|---|
| 3e0efb0 | 910268, 910560 | 1826, 905 |
| Streaming | 592156, 596768 | 819, 574 |

Mean sampled peak fell by 308.5 MiB (34.7%) in this loading interval.
This does not measure peak GPU memory or steady-state gameplay RSS.
The startup station captures at 960×540 matched pixel-for-pixel (RMSE 0).
The record test compares every material and mesh payload to the prior
in-memory parser. Scene counts stayed at 3,424,670 + 30,896 triangles.

Separate 960×540 runs, warmup 5 + 12 frames, same cloud session:

| Build | Window reveal s | FPS | 1% low |
|---|---:|---:|---:|
| 3e0efb0 | 26.02 | 0.481 | 0.445 |
| Streaming | 21.60 | 0.504 | 0.476 |

Timing is noisy. An earlier baseline station capture loaded park.bin in
748 ms. These runs do not establish a sustained FPS improvement or a
Windows launch time.

### Opening controls and tutorial hierarchy

Linux llvmpipe high compatibility local release without thin LTO, 960×540,
5 warmup + 12 frames. Repeated baseline and patch without compilation
overlap. Window reveal 26.49 → 24.94 s, FPS 0.477 → 0.485, 1% low
0.447 → 0.435. First baseline overlapped a build and was excluded.
No performance gain established. Station captures at 960×540 Japanese
and 854×480 English showed all buttons, tutorial markers and key hint.

### Station and cart metal scans, rail wear

Linux llvmpipe high compatibility local release without thin LTO, CHECK_CANOPY
960×540, 5 warmup + 12 frames. Updated the packed metal records locally
with the production detail encoder. The existing ORM blue channel now
distinguishes oxide from exposed metal. Running rails use their existing
vertex colours, preserving topology and wheel contact positions.

| Version | Reveal s | FPS | 1% low |
|---|---:|---:|---:|
| d4a202d | 25.42 | 0.688 | 0.603 |
| Separate rail map trial | 24.71 | 0.534 | 0.495 |
| Separate rail map trial | 22.59 | 0.753 | 0.684 |
| d4a202d | 23.91 | 0.938 | 0.859 |
| Final vertex wear | 20.04 | 0.890 | 0.842 |

Rejected the extra rail texture after lower FPS in both pairs. Final
FPS is inside the baseline range. No speedup established. Checked canopy,
boarding car and front ride screenshots. Hardware performance untested.

### Portrait contour and eyelid pass

Linux llvmpipe, high compatibility, local release without thin LTO,
CHECK_PORTRAITS=0 at 960×540, 12 warmup + 24 samples. Before e66c6ee
vs regenerated cast: reveal 15.72 → 11.17 s, FPS 1.138 → 1.348, 1% low
0.939 → 1.263. One run each, so no sustained speedup established.
The benchmark shows 15 portraits, not game launch or full park FPS.
Both builds used 269,478,428 bytes for data/people (du -sb).
Inspected both 1280×720 portrait pages and a seated car at 960×540.
All 28 guests and both staff were visible. Hair silhouettes and facial
expressions still read as stylised in close-ups.

### 193 — porous ground surfaces

Linux llvmpipe, compatibility high, local release without thin LTO,
CHECK_SCENERY=entrance 960×540, 5 warmup + 12 samples, one run each.
3685bd3 vs repacked ground maps (8 matching records, unchanged lengths):
reveal 36.17 → 36.09 s, FPS 0.443 → 0.434, 1% low 0.341 → 0.275,
max frame 2935 → 3638 ms. No demonstrated speedup. Short-run low
represents a single frame. Inspected entrance, trees and skyline;
subtle seam shading, distant lawn patches and thin crowns remain.

### 194 — directional cloud shading

CHECK_SCENERY=goods at 960×540 on Linux llvmpipe, compatibility high,
local release without thin LTO, 5 warmup + 12 samples. 6d2235a vs
coarse cloud gradient shading: reveal 42.96 → 37.16 s, FPS 0.325 →
0.462, 1% low 0.236 → 0.368. One short run per build, no causal
speedup claim. Reviewed the shop view with sky, rail and guests.

### 195 — stream preset course records

Before be403c3 vs streamed CV03/CV04. Linux local release without thin
LTO. Ran the secondary_presets_resolve test in separate processes
(1 warmup + 5 measured per binary, wait4 peak RSS). This exercises all
5 preset tables, secondary loading and reuse of primary tasks.
Median peak 206.02 → 164.43 MiB (-20.2%), median wall 243.55 → 234.37 ms.
This is test process memory, not total park memory or a switch latency.

Linux llvmpipe, CHECK_SCENERY=entrance 960×540, compatibility high,
5 warmup + 12 samples. First pair reveal 32.16 → 26.07 s, FPS
0.254 → 0.550, 1% low 0.038 → 0.476 (26.29 s outlier before).
Repeat reveal 26.52 → 27.40 s, FPS 0.538 → 0.441, 1% low 0.493 →
0.359. No consistent speed improvement. Both entrance images inspected;
normalized RMSE 0.00208, no obvious change to geometry or materials.

### 196 — viewport-centred reticle

Linux llvmpipe, local release without thin LTO, compatibility high,
960×540 opening menu, 5 warmup + 12 samples. 97b2331 vs new HUD:
reveal 23.79 → 29.91 s, FPS 0.439 → 0.331, low 0.395 → 0.270.
One short run per version, slower on this host. Screen check:
reticle centre moved from (480,360) to (480,270). Status fits one row.

### 197 — sound settings and tutorial spacing

Linux llvmpipe high compatibility, local release without thin LTO.
800×450 opening menu, 5 warmup + 12 frames, accc544 vs new layout:
reveal 23.15 → 30.25 s, FPS 0.471 → 0.495, low 0.375 → 0.465.
One run each, no speedup established. Checked settings in Japanese
at 800×450 and English at 720×450 with the tutorial visible.

### 198 — boarding canopy timber

4deddc9 vs 7 regenerated deck/wood color records, same packed lengths.
Local release without thin LTO, Linux llvmpipe high compatibility, 960×540
COASTER_NO_HUD=1, 5 warmup + 12 frames. Reveal 21.79 → 27.28 s, FPS
0.395 → 0.470, low 0.327 → 0.411. One short sample each, noisy.
Station view checked. Grain change subtle in the shaded ceiling.

### 199 — inner guide-wheel contact band

f34a529 vs mirrored guide wear, Linux llvmpipe high compatibility,
local release without thin LTO, 960×540 CHECK_QUEUE + CHECK_BOARDING
+ CHECK_CAR. Five warmup + 12 frames. Reveal 29.51 → 28.54 s,
FPS 0.352 → 0.331, low 0.342 → 0.301. Single sample, no speedup.
Boarding view inspected, inner face partially obscured by car and fence.
Checked inner vs outer colors and mesh seams across five preset tracks.

### 200 — portrait sheet 1, both pages inspected

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 10.24 → 13.88 s, FPS 1.258 → 1.346,
1% low 1.045 → 1.059. Single short runs, no sustained speed claim.

### 201 — skyline, denser conifer sprays

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 33.03 → 30.12 s, FPS 1.165 → 1.186,
1% low 1.107 → 1.083. Single short runs, no sustained speed claim.

### 202 — skyline, baked window tints, reuses stage 201 capture

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 30.12 → 34.11 s, FPS 1.186 → 0.989,
1% low 1.083 → 0.921. Single short runs, no sustained speed claim.

### 203 — skyline, solar haze, reuses stage 202 capture

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 34.11 → 30.79 s, FPS 0.989 → 0.881,
1% low 0.921 → 0.821. Single short runs, no sustained speed claim.

### 204 — entrance, linear-light timber and paving mipmaps

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 41.05 → 34.22 s, FPS 0.299 → 0.492,
1% low 0.242 → 0.411. Single short runs, no sustained speed claim.

### 205 — front seat, 403 of 10240 reversed directions corrected

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 24.70 → 27.17 s, FPS 0.354 → 0.361,
1% low 0.272 → 0.305. Single short runs, no sustained speed claim.

### 206 — front seat, render-only rails, reuses stage 205 capture

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 27.17 → 29.32 s, FPS 0.361 → 0.347,
1% low 0.305 → 0.276. Single short runs, no sustained speed claim.

All five tracks total 8,072,640 bytes of vertex and index payload
marked render-only instead of retained on the CPU after extraction.
Bounds verified on each cached section. This is not process RSS.
CHECK_PURCHASE=1 COASTER_BENCH_SWITCH=1 with the same settings:
first switch frame 2859.7 → 3327.3 ms, six-frame peak 3975.4 → 3463.5 ms,
FPS 0.329 → 0.328, low 0.252 → 0.227. No reliable timing win.

### 207 — portrait sheet, temple locks and jaw contour

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 9.15 → 10.31 s, FPS 1.484 → 1.308,
1% low 1.411 → 1.08. Single short runs, no sustained speed claim.

### 208 — skyline, nonuniform grass grid, unchanged 1707 terrain batches

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 26.89 → 28.82 s, FPS 1.206 → 1.155,
1% low 0.982 → 1.036. Single short runs, no sustained speed claim.

### 209 — skyline, four shared window variants, same baseline as previous output

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 28.82 → 27.19 s, FPS 1.155 → 1.047,
1% low 1.036 → 0.956. Single short runs, no sustained speed claim.

### 210 — skyline, 2071 secondary pine sprays, previous capture baseline

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 27.19 → 28.54 s, FPS 1.047 → 1.051,
1% low 0.956 → 0.819. Single short runs, no sustained speed claim.

### 211 — front seat, curved pine sprays

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 21.40 → 24.67 s, FPS 0.43 → 0.332,
1% low 0.323 → 0.262. Single short runs, no sustained speed claim.

### 212 — boarding, fixed carriage contact shading

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 56.63 → 33.82 s, FPS 0.278 → 0.254,
1% low 0.221 → 0.207. Single short runs, no sustained speed claim.
Baseline reveal still had 18 pipelines pending. Do not compare launch latency.

### 213 — boarding, bamboo UVs (baseline from 212)

Linux llvmpipe high compatibility, 960×540 local release without thin LTO,
5 warmup + 12 samples. Reveal 33.82 → 34.64 s, FPS 0.254 → 0.312,
1% low 0.207 → 0.29. Single short runs, no sustained speed claim.
Local imagery and timing for 211–213 use the same transforms applied to cached packed records in the test views. CI regenerates the full park from Godot.
