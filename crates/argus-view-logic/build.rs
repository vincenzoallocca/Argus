// The tests link like the application: `argus-app` puts an empty msvcrt.lib
// in the search path of everything that depends on it, so the runtime has to
// be named here as well.
#[path = "../../build-support/packed-text.rs"]
mod packed_text;
#[path = "../../build-support/windows-runtime.rs"]
mod windows_runtime;

use std::path::Path;

/// The interface's catalogs: every file of a language but the ones the
/// native layers and the installer read (`native`, `installer`).
const CATALOGS: [&str; 17] = [
    "actions",
    "common",
    "components",
    "connections",
    "details",
    "fileLock",
    "format",
    "history",
    "onboarding",
    "performance",
    "processes",
    "services",
    "settings",
    "shell",
    "startup",
    "tasks",
    "updates",
];

fn main() {
    windows_runtime::configure();
    for language in std::fs::read_dir("../../locales").unwrap() {
        let folder = language.unwrap().path();
        if !folder.is_dir() {
            continue;
        }
        let sections = CATALOGS.map(|name| {
            let json = packed_text::read(&folder.join(format!("{name}.json")));
            format!("\"{name}\":{json}")
        });
        let tag = Path::new(folder.file_name().unwrap()).display();
        packed_text::write(
            &format!("{tag}.json.z"),
            &format!("{{{}}}", sections.join(",")),
        );
    }
}
