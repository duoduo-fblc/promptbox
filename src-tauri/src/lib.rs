pub mod commands;
pub mod db;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use commands::prompt_library::{
        copy_prompt_to_clipboard, create_my_prompt, duplicate_built_in_prompt,
        export_prompt_library, import_prompt_library, list_built_in_prompts, list_my_prompts,
        record_prompt_use, search_prompt_library, update_my_prompt, PromptRepositoryState,
    };
    use tauri::{Emitter, Manager};
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let database_path = data_dir.join("promptbox.sqlite");
            let state = PromptRepositoryState::open(database_path)?;

            app.manage(state);
            app.global_shortcut()
                .on_shortcut("Alt+Q", |app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        if let Some(window) = app.get_webview_window("main") {
                            if let Err(error) = show_and_focus(&window) {
                                eprintln!("failed to show Quick Panel window: {error}");
                                return;
                            }
                        }

                        if let Err(error) = app.emit("quick-panel:open", ()) {
                            eprintln!("failed to open Quick Panel: {error}");
                        }
                    }
                })?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_my_prompts,
            export_prompt_library,
            import_prompt_library,
            list_built_in_prompts,
            search_prompt_library,
            copy_prompt_to_clipboard,
            record_prompt_use,
            create_my_prompt,
            update_my_prompt,
            duplicate_built_in_prompt,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PromptBox");
}

fn show_and_focus(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    window.show()?;
    window.set_focus()
}
