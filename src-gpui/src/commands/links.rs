use argus_app::commands as app_commands;

use super::HostShellPort;
use crate::REPO;

pub fn open_sensor_driver_page() -> Result<(), String> {
    app_commands::open_sensor_driver_page(&HostShellPort(None))
}

/// Opens the same project homepage shown in Settings and the installer.
pub fn open_homepage() -> Result<(), String> {
    app_commands::open_homepage(&HostShellPort(None))
}

/// Opens the source repository, where releases and issues are too.
pub fn open_repository() -> Result<(), String> {
    app_commands::open_repository(&HostShellPort(None), REPO)
}

/// Opens the website's download page in the interface language: where a
/// portable copy is sent for the installer.
pub fn open_download_page() -> Result<(), String> {
    app_commands::open_download_page(&HostShellPort(None))
}

/// Opens one of the project's pages named by `argus_app::commands::project_page`.
pub fn open_project_page(page: String) -> Result<(), String> {
    app_commands::open_project_page(&HostShellPort(None), REPO, page)
}

/// Opens the guide's section on resolving an error, in the interface's
/// language where the guide has it.
pub fn open_help(help: crate::help::Help) -> Result<(), String> {
    use argus_app::ports::ShellPort as _;
    HostShellPort(None).open_url(&help.url(app_commands::homepage(), argus_core::i18n::locale()))
}
