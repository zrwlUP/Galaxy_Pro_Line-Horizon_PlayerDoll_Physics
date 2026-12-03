![alt](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/logo.png?raw=true)

🇨🇳 [中文](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.md)
🇺🇸 [English](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.en.md)
🇷🇺 [Русский язык](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.ru.md)
🇯🇵 [日本語](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.ja.md)

# ギャラクシープロライン、永遠に終わらない！

ついでに言っておくけど、Horizon の GitHub リポジトリが失われたので、最近はこのプロジェクトを維持しないかもしれない

>⚠️AI が生成したコードも含まれるけど、これは Fabric 版『ギャラクシープロライン - 永遠に終わらない殺人』のラグドール物理とはまったく関係ない。完全にインターフェース上の必要から生じたものだ

Horizon には本来ラグドール物理が存在しなかった。それでも実装にはなるべく手を尽くした。欠落しているものが非常に多く、しかもたいていの人が読み解けない開発ドキュメントだったからだ

Horizon は正直まったく分からなかったため、AI に一緒に開発を手伝ってもらうしかなかった

Fabric 版では実際にはライセンス（ARR）を授予しない方針だったが、Horizon 自身の環境が非常に劣悪であることを考えると、こちらは公開することにした（Apache 2.0）。よければ、この先へ進めていってほしい。続けるかどうかは、あなた次第だ

---

# ギャラクシープロライン - Horizon プレイヤーのラグドール物理

Horizon におけるプレイヤーのラグドール物理の実装。

## 使い方？

通常の方法で Horizon Mod へインストールできないかもしれない。Horizon のインストールディレクトリ内の `horizon-native-mods` フォルダへ自分で配置し、ビルドも自分で実行する必要があるかもしれない

## コマンド

| コマンド | 効果 |
| --- | --- |
| /galaxyproline ragdoll | 自分自身のラグドールを生成する（装備と両手の手持ちアイテムも含む） |
| /galaxyproline ragdoll info | 存在するすべてのラグドールと、そのラグドールの装備・持ち物を表示する |
| /galaxyproline ragdoll policy [allow/deny] | 右クリックによる和政策を許可・禁止する（右クリックでラグドールをドラッグ、既定で有効） |
| /galaxyproline ragdoll grab | 直接操作する |
| /galaxyproline ragdoll delete <id> | ラグドールを1体（指定したもの）削除する |
| /galaxyproline ragdoll clear | すべてのラグドールを削除する |

このモッドは完璧ではないかもしれない。予期しないバグが出ることもあるだろう。しかし、これより良い方法はない。Horizon がより多くのインターフェースを公開するのを待つしかない
