// SPDX-License-Identifier: GPL-3.0-only
//! Keep an open handle for each temporary entry. RustV checks its kind
//! and compares identities before publication, traversal or cleanup.
mod host {
    use super::rustv::rv_Info;
    use std::{fs::File, io, path::PathBuf, sync::Arc};

    pub(crate) type Handle = Arc<File>;

    pub(super) fn rv_child(parent: PathBuf, leaf: String) -> PathBuf {
        parent.join(leaf)
    }

    pub(super) fn rv_remove_entry(name: PathBuf, directory: bool) -> Result<(), String> {
        let result = if directory {
            std::fs::remove_dir_all(name)
        } else {
            std::fs::remove_file(name)
        };
        result.map_err(|error| error.to_string())
    }

    #[cfg(unix)]
    pub(super) fn rv_open_entry(name: PathBuf) -> Result<Handle, String> {
        use rustix::fs::{open, Mode, OFlags};
        // Never follow a final link or block on a substituted FIFO.
        #[cfg(target_os = "linux")]
        let access = OFlags::PATH;
        #[cfg(not(target_os = "linux"))]
        let access = OFlags::RDONLY | OFlags::NONBLOCK;
        open(
            name,
            access | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map(|fd| Arc::new(File::from(fd)))
        .map_err(|e| io::Error::from(e).to_string())
    }

    #[cfg(unix)]
    pub(super) fn rv_information(handle: Handle) -> Result<rv_Info, String> {
        handle.metadata().map(info).map_err(|e| e.to_string())
    }

    // A writer can restore mode 000 before committing. Inspect the
    // name without requiring read access or following a final symlink.
    #[cfg(unix)]
    pub(super) fn rv_observe(name: PathBuf) -> Result<rv_Info, String> {
        std::fs::symlink_metadata(name)
            .map(info)
            .map_err(|e| e.to_string())
    }

    #[cfg(not(unix))]
    pub(super) fn rv_observe(name: PathBuf) -> Result<rv_Info, String> {
        rv_information(rv_open_entry(name)?)
    }

    #[cfg(unix)]
    fn info(info: std::fs::Metadata) -> rv_Info {
        use std::os::unix::fs::MetadataExt;
        rv_Info(
            info.is_dir(),
            info.is_file(),
            info.is_symlink(),
            info.dev(),
            info.ino(),
            0,
            false,
        )
    }

    #[cfg(windows)]
    pub(super) fn rv_open_entry(name: PathBuf) -> Result<Handle, String> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        };
        File::options()
            .access_mode(0)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(name)
            .map(Arc::new)
            .map_err(|e| e.to_string())
    }

    #[cfg(windows)]
    pub(super) fn rv_information(handle: Handle) -> Result<rv_Info, String> {
        use std::os::windows::{fs::MetadataExt, io::AsRawHandle};
        use windows_sys::Win32::Foundation::{
            ERROR_INVALID_FUNCTION, ERROR_INVALID_PARAMETER, ERROR_NOT_SUPPORTED,
        };
        use windows_sys::Win32::Storage::FileSystem::{
            FileIdInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
            BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_REPARSE_POINT, FILE_ID_INFO,
        };
        let info = handle.metadata().map_err(|e| e.to_string())?;
        let link = info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0;
        let raw = handle.as_raw_handle();
        let mut id = FILE_ID_INFO::default();
        // SAFETY: handle stays open and the class, size and output storage
        // all describe FILE_ID_INFO. Keep all 128 bits on ReFS.
        if unsafe {
            GetFileInformationByHandleEx(
                raw,
                FileIdInfo,
                (&raw mut id).cast(),
                size_of::<FILE_ID_INFO>() as u32,
            )
        } != 0
        {
            let index = u128::from_le_bytes(id.FileId.Identifier);
            return Ok(rv_Info(
                info.is_dir(),
                info.is_file(),
                link,
                id.VolumeSerialNumber,
                index as u64,
                (index >> 64) as u64,
                true,
            ));
        }
        let error = io::Error::last_os_error();
        // Only fall back on filesystems without the extended query.
        match error.raw_os_error().map(|v| v as u32) {
            Some(ERROR_INVALID_FUNCTION | ERROR_INVALID_PARAMETER | ERROR_NOT_SUPPORTED) => {}
            _ => return Err(error.to_string()),
        }
        let mut id = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: the same live handle and a writable output structure.
        if unsafe { GetFileInformationByHandle(raw, &mut id) } == 0 {
            return Err(io::Error::last_os_error().to_string());
        }
        let index = (u64::from(id.nFileIndexHigh) << 32) | u64::from(id.nFileIndexLow);
        Ok(rv_Info(
            info.is_dir(),
            info.is_file(),
            link,
            id.dwVolumeSerialNumber.into(),
            index,
            0,
            false,
        ))
    }

    #[cfg(not(any(windows, unix)))]
    pub(super) fn rv_open_entry(_: PathBuf) -> Result<Handle, String> {
        Err("file identity unavailable".to_owned())
    }

    #[cfg(not(any(windows, unix)))]
    pub(super) fn rv_information(_: Handle) -> Result<rv_Info, String> {
        Err("file identity unavailable".to_owned())
    }
}

include!(concat!(env!("RUSTV_CORE_DIR"), "/file_identity.rs"));
