//! The sign-in entry (`Run` value named after the product). Enabling it
//! writes the running executable. Run by the task manager replacement,
//! that is an interface copy in the privileged service's folder: it never gets
//! updates, and the next enable or restore of the replacement deletes it. So a
//! copy names the installed argus.exe instead.

use std::path::{Path, PathBuf};

use argus_core::{os_message, tr};
use windows::Win32::Foundation::WIN32_ERROR;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, REG_BINARY, REG_SZ, RRF_RT_REG_SZ,
    RegCloseKey, RegGetValueW, RegOpenKeyExW, RegSetKeyValueW, RegSetValueExW,
};
use windows::core::{PCWSTR, w};

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const APPROVED: PCWSTR =
    w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
/// The entry starts Argus in the tray.
const ARGS: &str = "--hidden";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn read(root: HKEY, key: PCWSTR, name: &str) -> Option<String> {
    let name = wide(name);
    let mut size = 0u32;
    let query = |data: Option<*mut core::ffi::c_void>, size: &mut u32| unsafe {
        RegGetValueW(
            root,
            key,
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            data,
            Some(size),
        )
    };
    if query(None, &mut size).is_err() || size > 64 * 1024 {
        return None;
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2)];
    query(Some(buf.as_mut_ptr().cast()), &mut size).ok().ok()?;
    let len = (size as usize / 2).saturating_sub(1).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

fn write(root: HKEY, key: PCWSTR, name: &str, value: &str) -> Result<(), WIN32_ERROR> {
    let name = wide(name);
    let data = wide(value);
    let result = unsafe {
        RegSetKeyValueW(
            root,
            key,
            PCWSTR(name.as_ptr()),
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            (data.len() * 2) as u32,
        )
    };
    if result.is_ok() { Ok(()) } else { Err(result) }
}

/// Marks the entry enabled in the Startup apps list.
fn approve(name: &str) {
    let mut key = HKEY::default();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, APPROVED, None, KEY_SET_VALUE, &mut key) }.is_ok()
    {
        let name = wide(name);
        let mut enabled = [0u8; 12];
        enabled[0] = 2;
        unsafe {
            let _ = RegSetValueExW(key, PCWSTR(name.as_ptr()), None, REG_BINARY, Some(&enabled));
            let _ = RegCloseKey(key);
        }
    }
}

/// `argus-taskmgr-ui.exe`, as the replacement names its copy (Argus 0.5 and
/// earlier: `argus-taskmgr-ui-<GUID>.exe`), or the name a replaced copy keeps.
pub fn is_interface_copy(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(argus_service::taskmgr::is_interface_name)
}

/// The program and the arguments of a `Run` command (`"<exe>" [args]`).
#[cfg(test)]
fn split(command: &str) -> Option<(&str, &str)> {
    let rest = command.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some((&rest[..end], rest[end + 1..].trim_start()))
}

fn command(program: &Path, args: &str) -> String {
    let program = format!("\"{}\"", program.display());
    if args.is_empty() {
        program
    } else {
        format!("{program} {args}")
    }
}

/// The argus.exe the installer put in place: per machine, so recorded under
/// HKLM, which only administrators can change.
pub(crate) fn installed(product: &str) -> Option<PathBuf> {
    let key = wide(&format!(
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{product}"
    ));
    let key = PCWSTR(key.as_ptr());
    let path = install_path(
        &read(HKEY_LOCAL_MACHINE, key, "InstallLocation")?,
        &read(HKEY_LOCAL_MACHINE, key, "MainBinaryName")?,
    )?;
    path.is_file().then_some(path)
}

/// The executable an uninstall entry's InstallLocation (the installer writes
/// it quoted) and MainBinaryName name.
fn install_path(location: &str, binary: &str) -> Option<PathBuf> {
    let dir = location.trim().trim_matches('"');
    if dir.is_empty() || binary.is_empty() || binary.contains(['\\', '/']) {
        return None;
    }
    let path = Path::new(dir).join(binary);
    (!is_interface_copy(&path)).then_some(path)
}

pub fn running_as_copy() -> bool {
    std::env::current_exe().is_ok_and(|exe| is_interface_copy(&exe))
}

/// Turns the entry on from an interface copy: for the installed argus.exe,
/// or not at all.
pub fn enable_installed(product: &str) -> Result<(), String> {
    let exe = installed(product).ok_or_else(|| tr!("host.autostartNotInstalled"))?;
    enable_path(product, &exe)
}
pub fn enable_path(product: &str, exe: &Path) -> Result<(), String> {
    write(HKEY_CURRENT_USER, RUN, product, &command(exe, ARGS)).map_err(os_text)?;
    approve(product);
    Ok(())
}
pub fn enable_admin(app: &crate::native_runtime::Host, path: &Path) -> Result<(), String> {
    let args = format!(
        "{} {ARGS}",
        argus_service::admin::launcher_arguments(&app.config().identifier)
    );
    write(
        HKEY_CURRENT_USER,
        RUN,
        &app.package_info().name,
        &command(path, args.trim()),
    )
    .map_err(os_text)?;
    approve(&app.package_info().name);
    Ok(())
}

/// Retarget only an existing Argus entry, preserving StartupApproved state.
pub fn follow_admin(app: &crate::native_runtime::Host, previous_source: Option<&Path>) {
    let product = &app.package_info().name;
    if read(HKEY_CURRENT_USER, RUN, product).is_none() {
        return;
    }
    let target = argus_service::admin::launcher(&app.config().identifier)
        .or_else(|| previous_source.map(Path::to_path_buf));
    if let Some(path) = target {
        let args = format!(
            "{} {ARGS}",
            argus_service::admin::launcher_arguments(&app.config().identifier)
        );
        if let Err(code) = write(
            HKEY_CURRENT_USER,
            RUN,
            product,
            &command(&path, args.trim()),
        ) {
            log::warn!("administrator startup Run entry: {}", code.0);
        }
    }
}

pub fn enabled(product: &str) -> bool {
    read(HKEY_CURRENT_USER, RUN, product).is_some()
}

pub fn enable_current(product: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| os_message::io_error(&e))?;
    write(HKEY_CURRENT_USER, RUN, product, &command(&exe, ARGS)).map_err(os_text)?;
    approve(product);
    Ok(())
}

pub fn disable(product: &str) -> Result<(), String> {
    use windows::Win32::System::Registry::RegDeleteKeyValueW;
    let name = wide(product);
    let result = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, PCWSTR(name.as_ptr())) };
    if result.is_ok() || result.0 == 2 {
        Ok(())
    } else {
        Err(os_text(result))
    }
}

/// A failed registry call as the interface shows it: Windows's words in the
/// interface language where it has them, and the code.
fn os_text(code: WIN32_ERROR) -> String {
    os_message::io_error(&std::io::Error::from_raw_os_error(code.0 as i32))
}

/// Whether this image is a portable download rather than the installation:
/// the installed argus.exe, or a copy made from it (an administrator start's,
/// or the Task Manager replacement's), neither of which has the uninstaller
/// beside it. A portable download stays portable wherever it runs, even beside
/// another installation's uninstaller, and so does the Task Manager copy of
/// one when Argus is not installed.
pub(crate) fn is_portable(id: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return true;
    };
    let installed = installed(argus_app::config::product_name());
    let admin_source = argus_service::admin::is_copy(&exe, id)
        .then(|| argus_service::admin::source(id))
        .flatten();
    !installed_image(
        &exe,
        installed.as_deref(),
        admin_source.as_deref(),
        is_interface_copy(&exe),
    )
}

/// `exe` is the installed image, an administrator copy of it, or a Task
/// Manager interface copy while Argus is installed. A portable download sets
/// the replacement up too: with no installation, the copy is the portable
/// download's, and its installer would put a second Argus in Program Files
/// while the portable download stays as it was.
fn installed_image(
    exe: &Path,
    installed: Option<&Path>,
    admin_source: Option<&Path>,
    task_manager_copy: bool,
) -> bool {
    let same = |a: &Path, b: &Path| {
        let full = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        full(a)
            .to_string_lossy()
            .eq_ignore_ascii_case(&full(b).to_string_lossy())
    };
    installed.is_some_and(|installed| {
        task_manager_copy
            || same(exe, installed)
            || admin_source.is_some_and(|source| same(source, installed))
    })
}

/// Read-only package check, before single-instance routing or a window.
/// Exit 0 means an installed image, 1 a portable one.
pub fn run_mode() -> Option<i32> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    args.first()
        .is_some_and(|a| a == "--argus-updater-check")
        .then(|| {
            if args.len() == 1 {
                i32::from(is_portable(argus_app::config::identifier()))
            } else {
                87
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Registry::RegDeleteTreeW;

    #[test]
    fn interface_copies_are_told_by_name() {
        for copy in [
            r"C:\Program Files\Argus Privileged\argus-taskmgr-ui.exe",
            r"C:\Program Files\Argus Privileged\argus-taskmgr-ui.old-2.exe",
            r"C:\Program Files\Argus Privileged\argus-taskmgr-ui-d0a67540-30bd-4012-a790-1e6626c98fd5.exe",
        ] {
            assert!(is_interface_copy(Path::new(copy)), "{copy}");
            assert!(
                is_interface_copy(Path::new(&copy.to_ascii_uppercase())),
                "{copy}"
            );
        }
        assert!(!is_interface_copy(Path::new(
            r"C:\Program Files\Argus\argus.exe"
        )));
        assert!(!is_interface_copy(Path::new(
            r"C:\Program Files\Argus Privileged\argus-taskmgr-ui-x.exe"
        )));
        assert!(!is_interface_copy(Path::new(
            r"C:\Program Files\Argus Privileged\argus-taskmgr-launcher.exe"
        )));
    }

    #[test]
    fn the_installed_path_comes_from_the_uninstall_entry() {
        let installed = Some(PathBuf::from(r"C:\Program Files\Argus\argus.exe"));
        // The installer writes the folder quoted.
        assert_eq!(
            install_path(r#""C:\Program Files\Argus""#, "argus.exe"),
            installed
        );
        assert_eq!(
            install_path(r#" "C:\Program Files\Argus\" "#, "argus.exe"),
            installed
        );
        assert_eq!(
            install_path(r"C:\Program Files\Argus", "argus.exe"),
            installed
        );
        for (location, binary) in [
            ("", "argus.exe"),
            (r#""""#, "argus.exe"),
            (r"C:\Program Files\Argus", ""),
            (r"C:\Program Files\Argus", r"..\other.exe"),
            (r"C:\Program Files\Argus", "bin/argus.exe"),
            (
                r"C:\Program Files\Argus Privileged",
                "argus-taskmgr-ui-d0a67540-30bd-4012-a790-1e6626c98fd5.exe",
            ),
        ] {
            assert_eq!(install_path(location, binary), None, "{location} {binary}");
        }
    }

    #[test]
    fn copies_of_the_installation_update_through_the_installer() {
        let installed = Path::new(r"C:Program FilesArgusargus.exe");
        let portable = Path::new(r"C:Downloadsargus.exe");
        let copy = Path::new(r"C:UsersaAppDataLocaladminargus-admin-1.exe");
        assert!(installed_image(installed, Some(installed), None, false));
        assert!(installed_image(
            Path::new(r"c:program filesargusARGUS.EXE"),
            Some(installed),
            None,
            false
        ));
        assert!(!installed_image(portable, Some(installed), None, false));
        assert!(!installed_image(portable, None, None, false));
        assert!(installed_image(
            copy,
            Some(installed),
            Some(installed),
            false
        ));
        assert!(!installed_image(
            copy,
            Some(installed),
            Some(portable),
            false
        ));
        let interface = Path::new(r"C:\Program Files\Argus Privileged\argus-taskmgr-ui.exe");
        assert!(installed_image(interface, Some(installed), None, true));
    }

    /// A portable download sets the Task Manager replacement up as well. With
    /// no installation, its copy is told to download the new version rather
    /// than run an installer that would put another Argus in Program Files.
    #[test]
    fn the_task_manager_copy_of_a_portable_download_stays_portable() {
        let interface = Path::new(r"C:\Program Files\Argus Privileged\argus-taskmgr-ui.exe");
        assert!(!installed_image(interface, None, None, true));
    }

    #[test]
    fn strings_round_trip_through_the_registry() {
        // A scratch key of this test, never the Run key.
        struct Scratch(Vec<u16>);
        impl Drop for Scratch {
            fn drop(&mut self) {
                unsafe {
                    let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(self.0.as_ptr()));
                }
            }
        }
        let scratch = Scratch(wide(&format!(r"Software\ArgusTest-{}", std::process::id())));
        let key = PCWSTR(scratch.0.as_ptr());
        let long = "x".repeat(300);
        for value in [
            r#""C:\Program Files\Argus\argus.exe" --hidden"#,
            "",
            long.as_str(),
        ] {
            write(HKEY_CURRENT_USER, key, "Argus", value).unwrap();
            assert_eq!(
                read(HKEY_CURRENT_USER, key, "Argus").as_deref(),
                Some(value)
            );
        }
        assert_eq!(read(HKEY_CURRENT_USER, key, "Missing"), None);
        drop(scratch);
        let key = wide(&format!(r"Software\ArgusTest-{}", std::process::id()));
        assert_eq!(read(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()), "Argus"), None);
    }

    #[test]
    fn run_commands_split_into_program_and_arguments() {
        assert_eq!(
            split(r#""C:\Program Files\Argus\argus.exe" --hidden"#),
            Some((r"C:\Program Files\Argus\argus.exe", "--hidden"))
        );
        assert_eq!(
            split(r#""C:\Argus\argus.exe""#),
            Some((r"C:\Argus\argus.exe", ""))
        );
        assert_eq!(split(r"C:\Program Files\Argus\argus.exe --hidden"), None);
        assert_eq!(split(r#""C:\unterminated --hidden"#), None);
        assert_eq!(split("rundll32"), None);
        assert_eq!(
            command(Path::new(r"C:\Program Files\Argus\argus.exe"), "--hidden"),
            r#""C:\Program Files\Argus\argus.exe" --hidden"#
        );
        assert_eq!(
            command(Path::new(r"C:\Argus\argus.exe"), ""),
            r#""C:\Argus\argus.exe""#
        );
    }
}
