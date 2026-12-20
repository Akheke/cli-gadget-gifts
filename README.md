# CLI Gadget Gifts

Rustで作った、ターミナルで使えるシステム情報ツールと手軽に遊べる軽量ゲームのコレクションです。

| コマンド | できること |
| --- | --- |
| [hrcom](gadget/hrcom/README.md) | CPUやメモリの使用率を確認できます。警告が出ると、ゴーストが表情と一言で知らせます。 |
| [matrix_picker](gadget/matrix_picker/README.md) | 6×6の文字盤を縦・横に読み、3つの文字列を集めるパズルです。 |
| [square_avoider](gadget/square_avoider/README.md) | WASDか矢印キーで `@` を動かし、点滅する四角から逃げる回避ゲームです。 |

## 実行方法

Rust 2024 Edition に対応した Rust と Cargo を用意し、リポジトリのルートで遊びたいゲームや使いたいツールのコマンドを実行します。

```sh
cargo run -p hrcom -- --show cpu,memory --format table
cargo run -p matrix_picker
cargo run -p square_avoider
```

[hrcom の使い方](gadget/hrcom/README.md)には、JSON出力の例と警告の判定基準も掲載しています。

## License

[MIT](LICENSE.txt)
