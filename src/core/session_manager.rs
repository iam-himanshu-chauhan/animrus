use std::path::PathBuf;

use crate::dochandler::{AnimRusDocument, DocumentSettings};

pub struct ProjectSession {
    pub document: AnimRusDocument,
    pub file_path: Option<PathBuf>,
}

impl ProjectSession {
    pub fn new(settings: DocumentSettings) -> Self {
        let document = AnimRusDocument::new(settings);
        Self {
            document,
            file_path: None,
        }
    }
}
