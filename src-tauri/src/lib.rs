//! OS非依存のロジック（`automation`・`settings`）はTauriに依存させず、`cargo test` で検証する。
//! TauriとOS依存の処理は `desktop` feature の `desktop` モジュールと `platform` の各OS実装に閉じ込める。
pub mod app;
pub mod automation;
pub mod platform;
pub mod settings;
pub mod updates;

#[cfg(feature = "desktop")]
pub mod desktop;
