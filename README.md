# 遺跡探検トロッコ | Mochi Coaster Operator

Rust と Bevy 0.20.1 で動くジェットコースター運営シミュレーターです。乗車案内、安全確認、発車、運賃の設定やコース作りを楽しめます。

## ダウンロードと起動

[GitHub Releases](https://github.com/CreVisionStudio/coaster-simulator/releases) で **Rust + Bevy** と書かれたリリースの Assets から、お使いの環境用のファイルを選んでください。Source code には実行用のデータが含まれません。

| 環境 | 配布ファイル | 展開後の起動方法 |
| --- | --- | --- |
| Windows x64 | MochiCoasterOperator-windows-x86_64.zip | `start.cmd` を実行 |
| Linux x64 | MochiCoasterOperator-linux-x86_64.tar.gz | X11・Vulkan・ALSA のある環境で `./start.sh` を実行 |

実行ファイルと同じ場所に `data` フォルダーが必要です。アーカイブは丸ごと展開してください。プレイに Rust や Godot のインストールは不要です。

[操作方法・ソースからのビルド](bevy/README.md) · [素材とライセンス](THIRD_PARTY.md)

## 旧バージョン

[Godot 版 beta15](https://github.com/CreVisionStudio/coaster-simulator/releases/tag/beta15) には Android、Web、ARM、32ビット版もあります。Godot 版と Bevy 版のセーブデータの互換性は未確認です。元のシーンとスクリプトは Bevy 用データの生成にも使っています。

[Godot 版の説明と開発記録](GODOT.md)
