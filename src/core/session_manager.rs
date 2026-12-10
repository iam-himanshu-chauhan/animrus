use std::path::PathBuf;

use crate::dochandler::AnimRusDocument;

pub struct ProjectSession {
    pub document: AnimRusDocument,
    pub file_path: Option<PathBuf>,
}
