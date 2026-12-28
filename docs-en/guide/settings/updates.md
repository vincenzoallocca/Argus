# Updates

This page describes how to update Argus and how data is handled when upgrading from older versions. Argus does not check for or download updates by itself, and makes no network requests for them.

## How to update

1. Download the new version from the Argus releases page on GitHub.
2. For the installed version, run the new installer over the existing installation, without uninstalling first. For the portable version, replace the program file with the new one.

When the privileged service is installed, the installer updates the service within the same administrator authorization. When Task Manager replacement is enabled, replacement stays active and its UI and launcher are updated to the new version as well. If the installer cannot update the service, Argus asks whether to update it on the first launch after upgrading; see [Permissions](permissions.md).

If another program holds the Argus executable open, the installer displays the locking process, error code, and diagnostic log path; close the blocking program and click **Retry** to continue, or click **Cancel** to keep the older version.

## Upgrading from older versions and data

When upgrading from v0.5.0 and later, app settings, interface preferences, and logs are preserved, and history files written by v0.6.0 and later remain viewable. History files written by v0.5.0 cannot be viewed; to keep them, exit Argus and back up the history folder before upgrading.

> [!WARNING]
> Before downgrading to an older version of Argus, back up `%APPDATA%\dev.argus.taskmanager\settings.json` and the history folder: older versions cannot read newer history and process observation files, and saving settings in an older version drops configuration keys added in newer releases (such as newly added monitor thresholds).

For implementation details, see [Native host](../../architecture/host.md).
