fn main() {
    for path in [
        "windows.rc",
        "../assets/gputw-mcp.ico",
        "../assets/tray-starting.ico",
        "../assets/tray-connected.ico",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    embed_resource::compile("windows.rc", embed_resource::NONE)
        .manifest_required()
        .expect("compile Windows icon resources");
}
