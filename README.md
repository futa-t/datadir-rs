# datadir

## データディレクトリ作るやつ
アプリのデータディレクトリをぱっとつくれるようにするやつ

```rust
# use datadir::DataDir;

let data_dir = DataDir::from_exe();
let config_path = data_dir.join("config.toml");
```