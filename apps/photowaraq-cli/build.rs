//! Records the checkout's git commit for `--version` (`git_checkout.rs`, every target), and on
//! Windows only embeds the app icon and version info (VERSIONINFO) into `photowaraq-cli.exe`.
//!
//! On every other target the Windows part does nothing, even when `PHOTOWARAQ_REQUIRE_WINRES` is set. A
//! missing resource compiler is a warning, so a cross-compile from macOS or Linux still links,
//! unless `PHOTOWARAQ_REQUIRE_WINRES=1` (set by the release packaging script) turns it into a
//! build error.

#[path = "../photowaraq/git_checkout.rs"]
mod git_checkout;

/// Embeds the Windows resources and delay-loads the print-only system DLLs (#8272).
fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/photowaraq.ico");
    println!("cargo:rerun-if-env-changed=PHOTOWARAQ_REQUIRE_WINRES");
    println!("cargo:rerun-if-changed=../photowaraq/git_checkout.rs");
    git_checkout::emit();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    // Printing to PDF (winprint's `PdfCreateRenderer`) imports Windows.Data.Pdf.dll, and its
    // printer options (the Print Ticket API) import prntvpt.dll; stripped Windows images (NTLite,
    // some N/LTSC builds) lack them. A load-time import stops the exe from starting at all
    // ("windows.data.pdf.dll was not found", #5884; "prntvpt.dll", #8272), so load them on first
    // use; the print commands check for them first and report an error instead.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:windows.data.pdf.dll");
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:prntvpt.dll");
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
    }
    let mut res = winresource::WindowsResource::new();
    // FileVersion / ProductVersion strings and the numeric FILEVERSION / PRODUCTVERSION are left
    // to `WindowsResource::new`, which reads the Cargo package version. A pre-release such as
    // `1.2.3-rc.1` stays in the strings; the numeric fields are `1.2.3.0`.
    res.set_icon("../../assets/app-icon/photowaraq.ico")
        .set("ProductName", "PhotoWaraq")
        .set("FileDescription", "PhotoWaraq command-line interface")
        .set("CompanyName", "Waraq")
        .set("LegalCopyright", "Waraq. Open-source licences: see the licenses folder.")
        .set("OriginalFilename", "photowaraq-cli.exe")
        .set("InternalName", "photowaraq-cli");
    if let Err(err) = res.compile() {
        if std::env::var_os("PHOTOWARAQ_REQUIRE_WINRES").is_some() {
            return Err(std::io::Error::other(format!(
                "embedding Windows resources into photowaraq-cli.exe failed: {err}. \
                 Install the Windows SDK resource compiler (rc.exe) or mingw-w64 windres and rebuild."
            )));
        }
        println!("cargo:warning=photowaraq-cli.exe built without icon/version resources: {err}");
    }
    Ok(())
}
