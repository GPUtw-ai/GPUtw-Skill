fn main() {
    for path in [
        "windows.rc",
        "gputw-mcp.manifest",
        "../assets/gputw-mcp.ico",
        "../assets/tray-starting.ico",
        "../assets/tray-connected.ico",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    // Resolve imported DLLs such as winhttp.dll from System32 only, never from the package folder.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    // windows.rc embeds the application manifest; keep the linker from adding a second one.
    println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
    embed_resource::compile("windows.rc", embed_resource::NONE)
        .manifest_required()
        .expect("compile Windows icon resources");
}
