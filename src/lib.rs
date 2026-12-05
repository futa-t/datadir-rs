//! アプリケーションで利用するデータディレクトリのためのユーティリティ

use std::fs::create_dir_all;
use std::ops::Deref;
use std::path::{Path, PathBuf};

/// アプリケーションのデータディレクトリ構造体
///
/// # Examples
/// ```no_run
/// use datadir::DataDir;
///
/// // デフォルトでデータディレクトリを取得し、存在しなければ作成します
/// let data_dir = DataDir::default().create();
/// let config_path = data_dir.join("config.toml");
/// ```

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDir(PathBuf);

impl Deref for DataDir {
    type Target = PathBuf;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<Path> for DataDir {
    fn as_ref(&self) -> &Path {
        self.0.as_path()
    }
}

impl DataDir {
    /// 指定したパスを使います
    ///
    /// # Panics
    ///
    /// * 与えられたパスがディレクトリじゃない場合
    pub fn new(data_dir: impl AsRef<Path>) -> Self {
        let data_dir = data_dir.as_ref().to_path_buf();
        if !data_dir.is_dir() {
            panic!("data_dir must be directory")
        }
        Self(data_dir)
    }

    /// 実行ファイルの隣の`data/`を使います
    ///
    /// # Panics
    ///
    /// * 現在の実行ファイルのパスの取得に失敗した場合
    /// * 実行ファイルのディレクトリの取得に失敗した場合
    pub fn from_exe() -> Self {
        let exe = std::env::current_exe().unwrap();
        let exe_dir = exe.parent().unwrap();
        let data_dir = exe_dir.join("data");
        Self(data_dir)
    }

    /// 現在の作業ディレクトリの`data/`を使います
    ///
    /// # Panics
    ///
    /// * 現在の作業ディレクトリの取得に失敗した場合
    pub fn from_workdir() -> Self {
        let work_dir = std::env::current_dir().unwrap();
        let data_dir = work_dir.join("data");
        Self(data_dir)
    }

    /// `~/.local/share/<name>`を使います
    ///
    /// # Arguments
    /// * `name` - アプリケーション固有名
    ///
    /// /// # Panics
    ///
    /// * ホームディレクトリの取得に失敗した場合
    pub fn from_local_share(name: &str) -> Self {
        let home = std::env::home_dir().expect("failed get home directory");
        let data_dir = home.join(".local").join("share").join(name);
        Self(data_dir)
    }

    /// ディレクトリを作成します
    ///
    /// /// # Panics
    ///
    /// * ディレクトリの作成に失敗した場合
    pub fn create(self) -> Self {
        create_dir_all(&self).unwrap();
        self
    }
}

impl Default for DataDir {
    /// * Debug - [`DataDir::from_workdir`]
    /// * Release - [`DataDir::from_exe`]
    fn default() -> Self {
        if cfg!(debug_assertions) {
            Self::from_workdir()
        } else {
            Self::from_exe()
        }
    }
}
