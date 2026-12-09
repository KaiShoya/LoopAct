pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("LoopActを起動できませんでした");
}
