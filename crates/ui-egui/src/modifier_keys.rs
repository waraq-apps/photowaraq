//! The Modifier Keys panel: latching Shift, ⌘ and ⌥ for touch and pen users. Code that needs the held modifiers reads
//! `waraq::ui::runtime::pointer::mods(ctx)`, which includes the latched keys.

use waraq::ui::contract::Bind;
use waraq::ui::patterns::panels::ModifierKeysPanel;

use crate::PhotowaraqApp;

/// The Modifier Keys panel body: its buttons latch into `ShellUi::latched`, which `frame_input` hands to the
/// framework as `FrameInput::latched`.
pub(crate) fn panel(app: &mut PhotowaraqApp, ui: &mut egui::Ui) {
    ModifierKeysPanel::new(Bind::bound(&mut app.ui.shell.latched)).show(ui);
}
