# datadir

## データディレクトリ作るやつ
アプリのデータディレクトリをぱっとつくれるようにするやつ

```rust
# use datadir::DataDir;

let data_dir = DataDir::from_exe();
// フォルダを作成したい場合
// let data_dir = DataDir::from_exe().create();
let config_path = data_dir.join("config.toml");
```