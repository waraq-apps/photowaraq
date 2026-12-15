//! The licence lock of the desktop program: every Waraq program locks like PDFWaraq. The plan of each
//! user is set on waraqapps.com; the owner plan never locks. Without a valid licence the program does
//! not start working (no read-only mode: an image editor has no safe half-open state).
//!
//! Also here: Arabic as the interface language of a first launch.

use photowaraq_ui_egui::{LicenceGateFn, PhotowaraqApp};
use waraq_licence::ui::{Access, AppName, Gate, Lang};
use waraq_licence::{Config, LockPolicy};

/// The product id on waraqapps.com and the program's two names.
const PRODUCT: &str = "photo";
const NAME_ARABIC: &str = "صور ورق";

/// Start the gate and its background check; the app draws it in place of itself while it blocks.
pub fn gate() -> LicenceGateFn {
    let config = Config::new(PRODUCT, env!("CARGO_PKG_VERSION")).policy(LockPolicy::Refuse);
    let mut gate = Gate::start(config, AppName::new("PhotoWaraq", NAME_ARABIC));
    Box::new(move |ui, arabic, open_account| {
        if open_account {
            gate.open_account();
        }
        gate.show(ui, if arabic { Lang::Ar } else { Lang::En }) == Access::Blocked
    })
}

/// The first launch shows the interface in Arabic (the language menu changes it any time). Done once
/// per settings folder: a marker file records it, so a language chosen later is never overridden.
pub fn arabic_on_first_run(app: &mut PhotowaraqApp) {
    let Some(marker) = crate::app_dirs::config_dir().map(|dir| dir.join("first-run-arabic.done")) else { return };
    if marker.exists() {
        return;
    }
    if app.session.prefs().interface.language == "auto"
        && let Err(error) = app.run("prefs.set", serde_json::json!({"path": "interface.language", "value": "ar"}))
    {
        log::warn!("could not set the first-run language: {error}");
        return;
    }
    if let Err(error) = std::fs::write(&marker, b"") {
        log::warn!("could not record the first-run language: {error}");
    }
}
