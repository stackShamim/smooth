//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "Stacked")
        .set("FileDescription", "Stacked — Windows taskbar, Start & island shell (fork of Smooth)")
        .set("CompanyName", "stackShamim (based on Smooth by fursonek)")
        .set("OriginalFilename", "stacked.exe")
        .set("InternalName", "stacked")
        .set("LegalCopyright", "Stacked & Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
