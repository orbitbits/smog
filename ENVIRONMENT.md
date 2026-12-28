# Environment Variables for Smog

`smog` supports the following environment variables to control its user interface and processing:

- `SMOG_USE_GUI=1`: Use a built-in window for confirmation, progress and result (GUI mode). It needs a Wayland or X11 session. Without one, `smog` prints an error, exits with status `1` and does not touch anything
- `SMOG_USE_PROGRESSBAR=1`: Use only one terminal progress bar from `indicatif`, based on the total number of files
- `SMOG_THREADS=N`: Number of files processed at the same time (default: the number of CPUs). Values that are not a positive number are ignored
- `NO_COLOR=1`: Disable colors. Any non-empty value disables them

If `SMOG_USE_PROGRESSBAR=1` is set, it takes precedence over `SMOG_USE_GUI=1`.
Without `SMOG_USE_PROGRESSBAR=1`, the default terminal progress remains:

```text
smog: file.txt ▓▓▓▓▓▓▓▓▓▓  100%
```

## Example Usage

```sh
SMOG_USE_GUI=1 smog ~/my_folder
SMOG_USE_PROGRESSBAR=1 smog ~/my_folder
SMOG_THREADS=2 NO_COLOR=1 smog ~/my_folder
```

These variables are optional and can be set for a better user experience. See `smog --help` for more details.
