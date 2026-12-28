---
title: SMOG
section: 1
header: User Commands
---

# NAME

smog - secure data erasure for files, folders and block devices

# SYNOPSIS

**smog** \[*options*\] *target*...

**smog** \[*options*\] `--trash`

**smog** \[*options*\] `--free-space` *dir*

**smog** `--completions` *shell*

**smog** `--credits`

**sudo smog** \[*options*\] *device*

# DESCRIPTION

**smog** overwrites files, folders, free space and block devices before it removes them. Each pass writes a fixed pattern or random data. The last pass is always random.

Run **smog** as your regular user. Root is accepted only to wipe block devices.

Overwriting reaches only the blocks that the storage is asked to write. Some filesystems, SSDs and links keep copies that overwriting cannot reach. See LIMITS.

# OPTIONS

*target*...
: Files, folders, block devices or glob patterns, such as `*.txt` or `my/folder/*.txt`. Symbolic links are removed. They are never followed. A `*` does not match hidden files. Mount points inside a folder are skipped and reported. Cannot be combined with `--trash`, `--free-space`, `--completions` or `--credits`.

`--trash`
: Empty the trash of the user and the trash of each mounted volume. Cannot be combined with targets, `--free-space`, `--keep` or `--mode`. Refused when run as root.

`--free-space` *dir*
: Overwrite the free space of the filesystem that contains *dir*. The default is 1 pass. Cannot be combined with targets, `--trash`, `--keep`, `--mode`, `--verify` or `--force`. Refused when run as root.

`--confirm`
: Ask for a `[y/N]` answer before the operation starts. Without a terminal, the operation is canceled. With **SMOG_USE_GUI=1**, the window asks instead. Block devices always ask for a typed phrase, see BLOCK DEVICES.

`--dry-run`
: Show what would be done without changing anything. Cannot be combined with `--kill`.

**-n**, `--iterations` *N*
: Exact number of overwrite passes, from 1 to 100. The default is 3 for files and folders, and 1 for block devices and free space. For block devices, passes only apply in overwrite mode.

`--verify`
: Read the last pass back and compare it before the file is removed. Only the last pass is read back, after the kernel is asked to drop the cached pages of the file. Cannot be combined with `--free-space`. For block devices, it requires overwrite mode.

`--force`
: Also destroy read-only files. When opening the file for writing fails with a permission error, **smog** adds owner read and write permission first. Cannot be combined with `--free-space`.

`--keep`
: Overwrite the content but keep the file, with the same size and permissions. Long form only. Cannot be combined with `--trash`, `--free-space` or `--mode`.

`--mode` *MODE*
: Block device wipe mode: **overwrite** or **discard**. Only applies to block devices. Without it, an SSD that supports discard is discarded, unless **-n** or `--verify` is given. Any other device is overwritten. Cannot be combined with `--trash` or `--free-space`.

`--json`
: Write a JSON report to stdout after the operation. Messages go to stderr.

**-k**, `--kill`
: Close the terminal after everything succeeds. Only works in a terminal. Cannot be combined with `--dry-run`.

`--completions` *shell*
: Print a shell completion script to stdout, for example for **bash**, **zsh** or **fish**. Cannot be combined with other operations.

**-c**, `--credits`
: Show the credits, the license and the project page. Cannot be combined with other operations.

**-h**, `--help`
: Show the help.

**-V**, `--version`
: Show the version.

# BLOCK DEVICES

When a target is a block device, **smog** runs in disk-wipe mode with these rules:

- Wiping needs root. Dry runs do not need root.
- Refused devices:
  - a device that is mounted
  - an active swap device
  - a device below an in-use layer, such as LUKS, LVM or RAID
  - a device on the disk that holds `/`
  - a read-only device, or a device with no medium or no capacity
- The device is opened exclusively. The kernel refuses it when another driver holds it, and it cannot be mounted during the wipe.
- The device type (HDD or SSD) and the default mode are detected. Without `--mode`, an SSD that supports discard is discarded, and other devices are overwritten.
- Discard prints a warning. Discard tells the drive that the data is unused. The drive decides if and when the data is erased.
- After a discard, **smog** reads samples of the device again. If the old data can still be read, the wipe fails and suggests `--mode overwrite`. A sample check is not a proof of erasure.
- Overwriting an SSD prints a warning that its spare blocks cannot be reached.
- Before the wipe, **smog** shows the device, its type, model, size, partitions and the selected mode.
- The operation needs a typed phrase: `Type "WIPE /dev/sdX" to continue`. The phrase is typed in the window when **SMOG_USE_GUI=1** is set. Without a terminal or a window, the wipe is refused.
- Block devices cannot be combined with files or folders. `--keep` and `--force` do not apply to block devices. `--verify` and **-n** require overwrite mode.

# LIMITS

- **Copy-on-write and log-structured filesystems** (such as btrfs, zfs, bcachefs and f2fs) write new data to other blocks. Old blocks may remain until they are reused. Snapshots or other copies made by the filesystem can keep the data. **smog** warns when a file is on one of these filesystems.
- **SSDs and flash storage** may remap writes and keep spare blocks that overwriting cannot reach. **smog** warns when a file is on an SSD.
- **Hard links**: the content is overwritten for every name of the file, but only the name that was given is removed.
- **Free space** wiping does not reach blocks reserved for root, filesystem metadata, unused space inside existing files, or SSD spare blocks. The filesystem stays full until the operation ends, so other programs may fail to write meanwhile.
- `--verify` reads back only the last pass.
- **Devices** in discard mode depend on the drive. The drive decides if and when the data is erased.

# EXIT STATUS

**0**
: Everything was done.

**1**
: Something failed, was skipped or was canceled.

**2**
: Invalid usage.

# ENVIRONMENT

**SMOG_USE_GUI**=1
: Use a built-in window for confirmation, progress and result. It needs a Wayland or X11 session. Without one, **smog** prints an error, exits with status 1 and does not touch anything.

**SMOG_USE_PROGRESSBAR**=1
: Use one terminal progress bar for the total number of files. It takes precedence over **SMOG_USE_GUI**.

**SMOG_THREADS**=*N*
: Number of files processed at the same time. The default is the number of CPUs. Values that are not a positive number are ignored.

**NO_COLOR**=1
: Disable colors. Any non-empty value disables them.

# EXAMPLES

Remove a file without confirmation:

    smog file.txt

Show what would be destroyed, without changing anything:

    smog my_folder --dry-run

Remove a folder after a confirmation:

    smog my_folder --confirm

Remove files in batch with glob patterns:

    smog '*.txt'
    smog 'my/folder/*.txt'

Five passes, then read the last pass back before removing the file:

    smog secret.txt -n 5 --verify

Overwrite the content but keep the file, with the same size:

    smog secret.txt --keep

Destroy a read-only file that you own:

    smog --force readonly.txt

Empty the trash, with or without confirmation:

    smog --trash
    smog --trash --confirm

Overwrite the free space of the filesystem that contains your home directory, with two passes:

    smog --free-space ~ -n 2

Write a JSON report for scripts:

    smog --json file.txt > report.json

Print a shell completion script:

    smog --completions bash > smog.bash

Wipe a block device (root only):

    sudo smog /dev/sdX
    sudo smog /dev/sdX --mode overwrite
    sudo smog /dev/sdX --mode discard

# SEE ALSO

The project page at https://orbitbits.com/smog and the source at https://github.com/orbitbits/smog. The help text is available with `smog --help`.

# LICENSE

smog is free software. It is licensed under the GNU General Public License, version 3 only (GPL-3.0-only). The license does not cover the name and the logo of smog. See TRADEMARK_POLICY.md in the source.

This program comes with ABSOLUTELY NO WARRANTY. See the license text for details.

# AUTHORS

William C. Canin <https://williamcanin.orbitbits.com>. Maintained by OrbitBits.
