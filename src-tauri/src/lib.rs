pub mod commands;
pub mod db;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use commands::prompt_library::{
        create_my_prompt, list_my_prompts, update_my_prompt, PromptRepositoryState,
    };
    use tauri::Manager;

    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let database_path = data_dir.join("promptbox.sqlite");
            let state = PromptRepositoryState::open(database_path)?;

            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_my_prompts,
            create_my_prompt,
            update_my_prompt
        ])
        .run(tauri::generate_context!())
        .expect("error while running PromptBox");
}
