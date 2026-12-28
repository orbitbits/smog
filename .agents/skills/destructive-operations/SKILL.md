---
name: destructive-operations
description: Safety rules for code that overwrites, renames, truncates, discards or removes data in Smog. Use for any change to target resolution, shredding, trash, free space, block devices, confirmations, dry run or the report.
---

# Destructive operations

Assume that every bug destroys data. When there is doubt, refuse and explain.

## Order

1. Resolve the targets without following links.
2. Refuse what must not be touched.
3. Show what will be destroyed, when there is a question or a dry run.
4. Confirm. Devices always; files with `--confirm`.
5. Check again on the open descriptor.
6. Destroy.
7. Report what really happened.

Nothing is written before step 6. `--dry-run` stops before step 4 and uses the same
code as the real run until there, so that both agree.

## Files and folders

- Open with `O_NOFOLLOW` and compare the open file with the one that was listed.
- A symbolic link is removed; its destination is never touched.
- Mount points inside a folder are skipped and reported.
- Refuse `/`, HOME and the folders that contain HOME.
- A rename never replaces an existing entry (`RENAME_NOREPLACE`).
- Hard links: the content is shared with the other names.
- Handle FIFO, socket and device files by type. Opening a FIFO can block.
- Names may contain line breaks, control characters and bytes that are not UTF-8.
- Files are never destroyed as root.

## Block devices

- Only as root, never together with files.
- Refuse a device in use: mounted, swap, or below LUKS, LVM or RAID, including its
  partitions. Refuse read-only and empty devices.
- Open with `O_EXCL`, so that the kernel also refuses one in use.
- Show the device, then ask to type `WIPE <device>`. Never accept `y`, Enter or an
  environment variable instead.
- An accepted discard does not prove that the data is gone: samples are compared.

## Truth

- `sync` errors are failures: the data may still be only in memory.
- A canceled operation is reported as canceled.
- Never promise complete destruction. SSDs, snapshots and copy-on-write filesystems
  may keep old data. See "Limits" in the README.

## Tests

- Only temporary folders created by the test, and pure functions with fake `sysfs`
  and mount tables.
- A real device wipe is tested only in a virtual machine with virtual disks.
- The test of a refusal proves that the data survived, not only that an error
  appeared.
