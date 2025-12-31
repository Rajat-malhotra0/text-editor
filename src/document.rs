use std::fs;
use std::path::PathBuf;

pub struct Document {
    pub rows: Vec<String>,
    pub filename: Option<PathBuf>,
    pub dirty: bool,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            filename: None,
            dirty: false,
        }
    }
}

impl Document {
    pub fn open(filename: &str) -> anyhow::Result<Self> {
        let path = PathBuf::from(filename);
        if path.exists() {
            let contents = fs::read_to_string(&path)?;
            let rows = contents.lines().map(|s| s.to_string()).collect();
            Ok(Self { rows, filename: Some(path), dirty: false })
        } else {
            // File doesn't exist, create new document with that filename
            Ok(Self {
                rows: vec![String::new()],
                filename: Some(path),
                dirty: false,
            })
        }
    }

    pub fn save(&mut self) -> anyhow::Result<usize> {
        if let Some(filename) = &self.filename {
            let contents: String = self.rows.join("\n");
            let len = contents.len();
            fs::write(filename, &contents)?;
            self.dirty = false;
            Ok(len)
        } else {
            anyhow::bail!("No filename set")
        }
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn insert(&mut self, x: usize, y: usize, c: char) {
        if y > self.rows.len() {
            return;
        }
        self.dirty = true;
        if y == self.rows.len() {
            let mut row = String::new();
            row.push(c);
            self.rows.push(row);
        } else {
            let row = &mut self.rows[y];
            let byte_index = row.char_indices().map(|(i, _)| i).nth(x).unwrap_or(row.len());
            row.insert(byte_index, c);
        }
    }

    pub fn delete(&mut self, x: usize, y: usize) {
        if y >= self.rows.len() {
            return;
        }
        self.dirty = true;
        if x > 0 {
            let row = &mut self.rows[y];
            let byte_index = row.char_indices().map(|(i, _)| i).nth(x - 1).unwrap_or(row.len());
            row.remove(byte_index);
        } else if y > 0 {
            let current_row = self.rows.remove(y);
            let prev_row = &mut self.rows[y - 1];
            prev_row.push_str(&current_row);
        }
    }

    pub fn delete_forward(&mut self, x: usize, y: usize) {
        if y >= self.rows.len() {
            return;
        }
        let row_len = self.rows[y].chars().count();
        if x < row_len {
            self.dirty = true;
            let row = &mut self.rows[y];
            let byte_index = row.char_indices().map(|(i, _)| i).nth(x).unwrap_or(row.len());
            row.remove(byte_index);
        } else if y + 1 < self.rows.len() {
            self.dirty = true;
            let next_row = self.rows.remove(y + 1);
            self.rows[y].push_str(&next_row);
        }
    }

    pub fn insert_newline(&mut self, x: usize, y: usize) {
        if y > self.rows.len() {
            return;
        }
        self.dirty = true;
        if y == self.rows.len() {
            self.rows.push(String::new());
            return;
        }
        
        let row = &mut self.rows[y];
        let byte_index = row.char_indices().map(|(i, _)| i).nth(x).unwrap_or(row.len());
        let new_row = row.split_off(byte_index);
        self.rows.insert(y + 1, new_row);
    }
}
