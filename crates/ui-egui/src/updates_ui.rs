//! Updates are managed centrally by the owner after source review and approval.
//! Legacy entry points are deliberately inert for compatibility.

use crate::CadApp;

/// Compatibility state; contains no updater, worker, or pending network request.
#[derive(Default)]
pub struct Runtime {}

impl CadApp {
    /// Retained for host compatibility; centralized builds never enable checks.
    pub fn enable_update_check(&mut self) {}
}

/// Legacy command compatibility: no network, installation, or window changes.
pub fn check_now(_app: &mut CadApp) {}

/// No background update processing in centrally managed builds.
pub fn tick(_app: &mut CadApp, _ctx: &egui::Context) {}

/// No update prompt or restart action in centrally managed builds.
pub fn show(_app: &mut CadApp, _ctx: &egui::Context) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Services;
    use cadcraft_engine::Session;

    #[test]
    fn centrally_managed_updates_legacy_calls_are_inert() {
        let mut app = CadApp::new(Session::new(), Services::default());
        let ctx = egui::Context::default();
        app.enable_update_check();
        check_now(&mut app);
        tick(&mut app, &ctx);
        show(&mut app, &ctx);
        assert!(ctx.output(|o| o.commands.is_empty()));
        assert!(!crate::menus::UI_COMMANDS.iter().any(|(id, _, _, _)| *id == "ui.updates.check"));
    }
}
