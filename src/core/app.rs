use crate::core::page_manager::{Page, show_projects_page};
use crate::core::page_manager::{show_drawing_page, show_under_construction_page};
use crate::core::session_manager::ProjectSession;
use crate::core::workspace_manager::WorkSpace;

pub struct AnimrusApp {
    /// original project data
    pub workspace: WorkSpace,
    pub current_page: Page,
    pub active_project: Option<ProjectSession>,
}

impl AnimrusApp {
    pub fn new() -> Self {
        Self {
            workspace: WorkSpace::new(None),
            current_page: Page::ProjectWindow,
            active_project: None,
        }
    }
    // update the page
    pub fn change_page(&mut self, page: Page) {
        self.current_page = page;
    }
}

impl Default for AnimrusApp {
    fn default() -> Self {
        Self::new()
    }
}

impl eframe::App for AnimrusApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.workspace.input_manager.update(ui.ctx());

        let ctx = ui.ctx().clone();
        match self.current_page {
            Page::DrawingApp => {
                if let Some(session) = self.active_project.as_mut() {
                    let canvas_changed = self
                        .workspace
                        .canvas_manager
                        .update_compositor(&mut session.document);

                    if canvas_changed || self.workspace.canvas_manager.canvas_texture.is_none() {
                        self.workspace
                            .canvas_manager
                            .update_canvas_texture(&ctx, &session.document);
                    }
                }

                show_drawing_page(ui, self);
                self.workspace
                    .canvas_manager
                    .show_canvas(ui, &self.workspace.input_manager);
            }
            Page::About => {}
            Page::ProjectWindow => {
                show_projects_page(
                    ui,
                    || println!("creating new project"),
                    || println!("Opening a project"),
                );
            }
            _ => {
                show_under_construction_page(ui, "Warning", || {
                    self.change_page(Page::DrawingApp);
                });
            }
        }
    }
}
