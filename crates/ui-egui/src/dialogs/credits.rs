//! The About window's data: every contributor (GitHub login always; display and real names only with recorded
//! consent) and the AI models that helped. build.rs bakes the tables into the binary from
//! contributors/contributors.json; nothing is read at run time. Help › About is the shared Waraq
//! dialog (waraq-about), which has no contributor tabs.

use waraq::ui::dialog::DialogId;
use waraq::ui::patterns::form_dialogs::{Contributor as CreditedPerson, Credits, HostedReport, ModelCredit};
use waraq_about::{AboutDialog, AboutInfo, Lang};

use crate::PhotowaraqApp;

/// One contributor row as build.rs bakes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contributor {
    /// The GitHub login.
    pub login: &'static str,
    /// The display name, present only with recorded consent.
    pub display_name: Option<&'static str>,
    /// The real name, present only with recorded consent.
    pub real_name: Option<&'static str>,
    /// Merged pull requests.
    pub prs: u64,
    /// Commits.
    pub commits: u64,
    /// Lines added.
    pub lines_added: u64,
    /// Lines deleted.
    pub lines_deleted: u64,
    /// Binary assets added.
    pub binary_added: u64,
    /// Binary assets deleted.
    pub binary_deleted: u64,
    /// ISO 8601 UTC; empty for someone credited only through a merged PR.
    pub first_commit: &'static str,
    /// ISO 8601 UTC of the last commit; empty like `first_commit`.
    pub last_commit: &'static str,
}

/// One AI model row as build.rs bakes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    /// The company that made the model.
    pub company: &'static str,
    /// The model's name.
    pub model: &'static str,
    /// The model's version.
    pub version: &'static str,
    /// Commits the model took part in.
    pub commits: u64,
    /// Lines added.
    pub lines_added: u64,
    /// Lines deleted.
    pub lines_deleted: u64,
}

include!(concat!(env!("OUT_DIR"), "/credits.rs"));

/// The framework's credits rows, built from the baked tables.
pub fn credits() -> Credits {
    let people: Vec<CreditedPerson> = CONTRIBUTORS
        .iter()
        .map(|c| {
            let mut person = CreditedPerson::new(c.login)
                .counts(c.prs, c.commits)
                .lines(c.lines_added, c.lines_deleted)
                .binary(c.binary_added, c.binary_deleted)
                .active(c.first_commit, c.last_commit);
            if let Some(name) = c.display_name {
                person = person.display_name(name);
            }
            if let Some(name) = c.real_name {
                person = person.real_name(name);
            }
            person
        })
        .collect();
    let models: Vec<ModelCredit> =
        MODELS.iter().map(|m| ModelCredit::new(m.company, m.model, m.version).work(m.commits, m.lines_added, m.lines_deleted)).collect();
    Credits::new(people, models, TOTAL_COMMITS)
}

/// Shown on the dialog's "Licences and notices" page. The notices themselves ship unchanged as files.
const LICENCES: &str = "PhotoWaraq is free software under the MIT License or the Apache License 2.0.\n\
Copyright (c) 2026 Waraq and the authors of the software it is built on.\n\n\
Their copyright notices and the full licence texts are in the licenses folder beside the program.";

/// Help › About: the one About window every Waraq program shows.
#[derive(Default)]
pub struct About {
    dialog: AboutDialog,
    mark: Option<egui::TextureHandle>,
}

impl About {
    pub fn is_open(&self) -> bool {
        self.dialog.is_open()
    }

    pub fn close(&mut self) {
        self.dialog.close();
    }
}

/// Opens the About dialog.
pub fn open_about(app: &mut PhotowaraqApp) {
    app.about.dialog.open();
}

/// The shared dialog names its font weights; they follow the interface's own stack, so its look does not change.
fn kit_fonts_ready(ctx: &egui::Context) -> bool {
    let names = ["wq-regular", "wq-medium", "wq-semibold", "wq-bold"].map(|name| egui::FontFamily::Name(name.into()));
    let mut fonts = ctx.fonts(|f| f.definitions().clone());
    if names.iter().all(|family| fonts.families.contains_key(family)) {
        return true;
    }
    let base = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    for family in names {
        fonts.families.entry(family).or_insert_with(|| base.clone());
    }
    ctx.set_fonts(fonts);
    false
}

/// Draws the About dialog while it is open; Escape closes it and goes no further.
pub(crate) fn show_about(app: &mut PhotowaraqApp, ctx: &egui::Context) {
    if !app.about.is_open() {
        return;
    }
    if !kit_fonts_ready(ctx) {
        // The new families take effect on the next pass.
        ctx.request_repaint();
        return;
    }
    let version = photowaraq_engine::build_info::long_version();
    let mark = app.about.mark.get_or_insert_with(|| ctx.load_texture("waraq-about-mark", crate::panels::brand::decode(), egui::TextureOptions::LINEAR));
    let info = AboutInfo {
        name_ar: "صور ورق",
        name_en: crate::os_window::name_for(crate::os_window::identity()),
        version: &version,
        line_ar: "محرر الصور من ورق",
        line_en: "The Waraq image editor",
        mark: Some(egui::load::SizedTexture::from_handle(mark)),
        licences: LICENCES,
    };
    let lang = if crate::i18n::current().code() == "ar" { Lang::Ar } else { Lang::En };
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    app.about.dialog.show(ctx, &info, lang);
    if escape {
        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    }
}

/// Opens Help › System Info: the version line as the summary, the platform and graphics facts as lines.
pub fn open_system_info(app: &mut PhotowaraqApp) -> DialogId {
    let mut lines = crate::gpu_status::system_info_ui(app);
    let summary = if lines.is_empty() { String::new() } else { lines.remove(0) };
    app.framework.dialogs.open(HostedReport::new(tl!("System Info"), summary, lines))
}

/// The result pump (a `TAKERS` row): copies System Info. Each call takes only what the dialog filed since the
/// last call.
pub(crate) fn take(app: &mut PhotowaraqApp, ctx: &egui::Context) {
    // Issue reports take the English lines whatever the interface language, as the Copy button always has.
    if app.framework.dialogs.get_mut::<HostedReport>().and_then(HostedReport::take_copied).is_some() {
        ctx.copy_text(crate::gpu_status::system_info(app).join("\n"));
    }
}
