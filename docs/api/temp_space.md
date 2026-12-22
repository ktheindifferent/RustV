# Create temporary files and directories

Import `use sdk temp_space;` in a full SDK or a portable SDK built with `--package temp_space`. Each returned handle owns cleanup. Keep it alive while using its path; RustV removes the file or directory when the last handle is dropped.

Before cleanup, RustV checks that the original entry still occupies the path and
that the path is not a symbolic link or Windows reparse point. If verification
fails, cleanup is skipped; a renamed original must be removed separately.
If creation cannot capture an identity, it returns an error and may leave the
new entry behind rather than delete an unverified path.
This check is not atomic with deletion. Do not concurrently rename or replace
entries while their last handle is being dropped.

## Work in a temporary directory

Create a private scratch directory and an empty temporary file. The paths are available for standard filesystem operations, while the handles keep both entries alive.

```rustv
use sdk temp_space;

fn main() -> result<unit> {
    let directory = await_rust(temp_space.directory())?;
    let file = await_rust(temp_space.file())?;
    print(path_text(temp_space.directory_path(directory))?);
    print(path_text(temp_space.file_path(file))?);
    return ok(());
}
```

### `temp_space.directory`

Create a uniquely named directory under the operating system's temporary directory. The handle removes it and its contents when the last copy is dropped. Keep the handle alive for as long as any path inside the directory is needed.

### `temp_space.directory_path`

Return a copy of the directory path. This does not transfer cleanup ownership; retain the `Directory` handle while using the path.

### `temp_space.file`

Create a unique, empty temporary file. Its handle removes the file when the last copy is dropped. Use the returned path with RustV filesystem APIs while retaining the handle.

### `temp_space.file_path`

Return a copy of the file path. This does not transfer cleanup ownership; retain the `File` handle while using the path.
