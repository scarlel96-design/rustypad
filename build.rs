//! Embeds the application icon and version information into the Windows binary.

fn main() {
    println!("cargo:rerun-if-changed=assets/windows/rustypad.rc");
    println!("cargo:rerun-if-changed=assets/windows/rustypad.ico");

    #[cfg(windows)]
    embed_resource::compile(
        "assets/windows/rustypad.rc",
        embed_resource::ParamsIncludeDirs(["assets/windows"]),
    )
    .manifest_optional()
    .expect("failed to compile Windows resources");
}
