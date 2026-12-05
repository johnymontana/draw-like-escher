//! Each mounted drawing tool supplies a reading view from the same live state it renders.
use crate::printing::escape_html;
use gpui::App;
use std::path::Path;

pub(crate) trait ReadableTool {
    fn reading(&self, cx: &App) -> ToolReading;
}

pub(crate) struct ToolReading {
    pub title: String,
    pub body: String,
}

impl ToolReading {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.into(),
            body: format!("<h1>{}</h1>", escape_html(title)),
        }
    }

    pub fn heading(&mut self, text: &str) {
        self.body
            .push_str(&format!("<h2>{}</h2>", escape_html(text)));
    }

    pub fn paragraph(&mut self, text: impl AsRef<str>) {
        let text = text.as_ref();
        if !text.is_empty() {
            self.body.push_str(&format!("<p>{}</p>", escape_html(text)));
        }
    }

    pub fn image(&mut self, path: &Path, description: &str) {
        self.oriented_image(path, description, false);
    }

    pub fn oriented_image(&mut self, path: &Path, description: &str, reflect: bool) {
        match crate::player::accessibility::reading_image(path, description) {
            Ok(img) => self
                .body
                .push_str(&crate::handedness::orient_html(img, reflect)),
            Err(_) => self.paragraph(description),
        }
    }
}
