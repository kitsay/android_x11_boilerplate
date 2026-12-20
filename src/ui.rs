use slint::ComponentHandle;

slint::slint! {
    import { VerticalBox, HorizontalBox, LineEdit, TextEdit, Button } from "std-widgets.slint";

    export component AppWindow inherits Window {
        title: "Writing Pad";
        background: #18181b;

        in-out property <string> doc-title: "Untitled Note";
        in-out property <string> body-text: "";
        in-out property <length> editor-font-size: 16px;
        in-out property <int> char-count: 0;
        in-out property <int> word-count: 0;
        in-out property <string> status-msg: "Ready";

        callback text-edited(string);
        callback save-requested(string, string);
        callback clear-requested();

        VerticalBox {
            padding: 16px;
            spacing: 12px;

            // Top toolbar: Document title + font controls + Save/Clear
            HorizontalBox {
                spacing: 8px;
                padding: 0px;

                LineEdit {
                    text <=> root.doc-title;
                    placeholder-text: "Note title...";
                    font-size: 16px;
                    horizontal-stretch: 1;
                }

                Button {
                    text: "A-";
                    clicked => {
                        if (root.editor-font-size > 12px) {
                            root.editor-font-size -= 2px;
                        }
                    }
                }

                Button {
                    text: "A+";
                    clicked => {
                        if (root.editor-font-size < 28px) {
                            root.editor-font-size += 2px;
                        }
                    }
                }

                Button {
                    text: "Clear";
                    clicked => {
                        root.body-text = "";
                        root.char-count = 0;
                        root.word-count = 0;
                        root.status-msg = "Cleared";
                        root.clear-requested();
                    }
                }

                Button {
                    text: "Save";
                    primary: true;
                    clicked => {
                        root.save-requested(root.doc-title, root.body-text);
                    }
                }
            }

            // Main writing area
            Rectangle {
                background: #202024;
                border-radius: 10px;
                border-width: 1px;
                border-color: #323238;
                vertical-stretch: 1;

                TextEdit {
                    x: 8px;
                    y: 8px;
                    width: parent.width - 16px;
                    height: parent.height - 16px;
                    text <=> root.body-text;
                    font-size: root.editor-font-size;
                    wrap: word-wrap;
                    edited(new-text) => {
                        root.char-count = new-text.character-count;
                        root.status-msg = "Unsaved";
                        root.text-edited(new-text);
                    }
                }
            }

            // Bottom status bar
            HorizontalBox {
                padding: 0px;
                spacing: 16px;

                Text {
                    text: root.word-count + " words  •  " + root.char-count + " chars";
                    color: #a1a1aa;
                    font-size: 13px;
                    horizontal-stretch: 1;
                }

                Text {
                    text: root.status-msg;
                    color: #71717a;
                    font-size: 13px;
                }
            }
        }
    }
}

pub fn create_ui() -> Result<AppWindow, slint::PlatformError> {
    let ui = AppWindow::new()?;

    // Compute accurate word count in Rust whenever the user types
    let ui_weak = ui.as_weak();
    ui.on_text_edited(move |text| {
        if let Some(ui) = ui_weak.upgrade() {
            let words = text.split_whitespace().count() as i32;
            ui.set_word_count(words);
        }
    });

    // Save note locally to disk
    let ui_weak = ui.as_weak();
    ui.on_save_requested(move |title, body| {
        if let Some(ui) = ui_weak.upgrade() {
            let safe_name: String = title
                .chars()
                .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                .collect();
            let filename = if safe_name.is_empty() {
                "note.txt".to_string()
            } else {
                format!("{safe_name}.txt")
            };

            match std::fs::write(&filename, body.as_str()) {
                Ok(_) => ui.set_status_msg(format!("Saved: {filename}").into()),
                Err(e) => ui.set_status_msg(format!("Save failed: {e}").into()),
            }
        }
    });

    Ok(ui)
}

