---
name: memory-safety
description: Memory, integer and thread safety in Smog. Use when code has unsafe, libc or ioctl calls, raw file descriptors, buffers, offsets, sizes, casts, threads or shared state, or when reviewing any of them.
---

# Memory safety

Safe Rust is the default. In this project `unsafe` exists only for the ioctl calls
in `smog/src/disk.rs`. Clippy rejects `unsafe` without a `SAFETY:` comment.

## unsafe

- First look for a safe function in `std` or `nix`.
- One operation in each block, as small as possible, inside a safe function that
  checks its own conditions.
- `SAFETY:` says why the call is valid: what the kernel reads or writes, its size,
  and what keeps it alive. "This is safe" is not a reason.
- Match the exact type of the kernel interface: `BLKGETSIZE64` writes a `u64`,
  `BLKDISCARD` reads two `u64`. Read the kernel header; never guess.
- Check the return value and read `io::Error::last_os_error()` immediately, before
  any other call.
- Never `transmute`, `static mut`, or `mem::zeroed` for a type that does not allow
  zeros.

```rust
let mut bytes = 0u64;
// SAFETY: BLKGETSIZE64 writes one u64 to the pointer, which `bytes` provides.
let rc = unsafe { libc::ioctl(file.as_raw_fd(), BLKGETSIZE64, &mut bytes) };
if rc < 0 {
  return Err(io::Error::last_os_error());
}
```

## Files

- Keep `File` or `OwnedFd`. `as_raw_fd()` only for the duration of a call.
- Never build a `File` from a number that another object still owns.
- Check and use the same descriptor. Checking a path and then opening it again
  allows someone to replace it in between.

## Numbers

- Sizes and offsets are `u64`. Convert with `try_from`; `as` only when the value
  certainly fits.
- `checked_*` or `saturating_*` for sums and products with sizes from the system.
  Release builds do not detect overflow, and a wrong offset overwrites the wrong
  place.
- Division: prove that the divisor is not zero.

## Buffers

- Constant size, reused. Never the size of the file.
- `get`, `chunks` and iterators instead of indexes that come from outside.
- `read` and `write` may do less than asked: use the `_exact` and `_all` versions.
- Do not keep file contents longer than needed, and never print them.

## Threads

- Prefer ownership, channels and `rayon`. Shared state is `Arc` with atomics or a
  `Mutex` held for a short time.
- Never hold a lock during a disk operation or while talking to the window.
- A panic in a worker must not become success.
- Cancellation is always reported.

## Verify

`make check`. An ioctl can only be proved in a virtual machine with a virtual disk;
say so when that did not run.
