//! OS非依存のロジックはこのクレート直下に置き、`cargo test` で検証する。
//! Tauri とOS依存の処理は `desktop` feature の `desktop` モジュールに閉じ込める。
#[cfg(feature = "desktop")]
pub mod desktop;
