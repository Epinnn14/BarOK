//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/barok.ico")
        .set_manifest_file("res/barok.manifest")
        .set("ProductName", "BarOK")
        .set("FileDescription", "BarOK")
        .set("CompanyName", "Epinnn14")
        .set("OriginalFilename", "barok.exe")
        .set("InternalName", "barok")
        .set("LegalCopyright", "Epinnn14 and the Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
