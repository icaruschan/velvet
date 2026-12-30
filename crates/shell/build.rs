//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "Velvet")
        .set("FileDescription", "Velvet")
        .set("CompanyName", "Velvet contributors (based on Smooth by fursonek)")
        .set("OriginalFilename", "velvet.exe")
        .set("InternalName", "velvet")
        .set("LegalCopyright", "Velvet contributors, Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
