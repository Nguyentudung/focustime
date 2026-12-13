fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/logo/focustime.rc");
        println!("cargo:rerun-if-changed=assets/logo/logo-icon.ico");
        // The icon must be embedded in the executable for Explorer and the taskbar.
        // Fail a Windows build if the runner cannot compile the resource.
        embed_resource::compile("assets/logo/focustime.rc", embed_resource::NONE)
            .manifest_required()
            .expect("Windows icon resource must compile");
    }
}
