mod editor;
mod terminal;
mod document;

use editor::Editor;

fn main() -> anyhow::Result<()> {
    let mut editor = Editor::default();
    editor.run();
    Ok(())
}
