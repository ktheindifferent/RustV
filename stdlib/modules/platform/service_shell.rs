// SPDX-License-Identifier: GPL-3.0-only
//! Windows Shell links for the existing timer integration. All COM references
//! are local to one call and released before leaving its apartment.
use std::{
    ffi::{c_void, OsStr},
    io,
    os::windows::ffi::OsStrExt,
    path::Path,
    ptr,
};
use windows_sys::{
    core::{IUnknown_Vtbl, GUID, HRESULT},
    Win32::{
        Foundation::RPC_E_CHANGED_MODE,
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED, STGM_READ,
        },
        UI::Shell::ShellLink,
    },
};

// The Windows SDK declares IShellLinkW in shobjidl_core.h and IPersistFile
// in objidl.h. Preserve their inherited slots. Opaque slots are never called.
const LINK: GUID = GUID::from_u128(0x000214f9_0000_0000_c000_000000000046);
const FILE: GUID = GUID::from_u128(0x0000010b_0000_0000_c000_000000000046);
type Raw = *mut c_void;
type GetWide = unsafe extern "system" fn(Raw, *mut u16, i32) -> HRESULT;
type SetWide = unsafe extern "system" fn(Raw, *const u16) -> HRESULT;

#[repr(C)]
struct Link {
    base: IUnknown_Vtbl,
    path_and_id_list: [usize; 3],
    get_description: GetWide,
    set_description: SetWide,
    working_directory: [usize; 2],
    get_arguments: GetWide,
    set_arguments: SetWide,
    hotkey_show_icon: [usize; 6],
    set_relative_path: usize,
    resolve: usize,
    set_path: SetWide,
}

#[repr(C)]
struct File {
    base: IUnknown_Vtbl,
    get_class_id: usize,
    is_dirty: usize,
    load: unsafe extern "system" fn(Raw, *const u16, u32) -> HRESULT,
    save: unsafe extern "system" fn(Raw, *const u16, i32) -> HRESULT,
}

fn status(code: HRESULT) -> io::Result<()> {
    if code < 0 {
        Err(io::Error::from_raw_os_error(code))
    } else {
        Ok(())
    }
}

struct Apartment(bool);
impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: A successful CoInitializeEx, including S_FALSE, is
            // balanced exactly once on the thread that called it.
            unsafe { CoUninitialize() }
        }
    }
}

// An acquired interface owns exactly one reference. Neither pointer is
// exported or stored outside with_link.
struct Interface(*mut c_void);
impl Drop for Interface {
    fn drop(&mut self) {
        // SAFETY: Every COM interface starts with the IUnknown methods.
        unsafe {
            let table = *self.0.cast::<*const IUnknown_Vtbl>();
            ((*table).Release)(self.0);
        }
    }
}

fn with_link<T>(action: impl FnOnce(Raw, &Link, Raw, &File) -> io::Result<T>) -> io::Result<T> {
    // SAFETY: The CLSID and two interface IDs above identify the Shell's
    // in-process link implementation. Successful acquisition initializes
    // the output pointer and owns one reference. The guards unwind in
    // reverse order, including on a failed query or a failed operation.
    unsafe {
        let init = CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32);
        if init != RPC_E_CHANGED_MODE {
            status(init)?;
        }
        let _apartment = Apartment(init >= 0);
        let mut raw = ptr::null_mut();
        status(CoCreateInstance(
            &ShellLink,
            ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &LINK,
            &mut raw,
        ))?;
        if raw.is_null() {
            return Err(io::Error::other("missing Shell link interface"));
        }
        let link = Interface(raw);
        let shell = &**raw.cast::<*const Link>();
        let mut raw = ptr::null_mut();
        status((shell.base.QueryInterface)(link.0, &FILE, &mut raw))?;
        if raw.is_null() {
            return Err(io::Error::other("missing file interface"));
        }
        let file = Interface(raw);
        let storage = &**raw.cast::<*const File>();
        action(link.0, shell, file.0, storage)
    }
}

fn wide(value: &OsStr) -> io::Result<Vec<u16>> {
    let mut units: Vec<_> = value.encode_wide().collect();
    if units.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "embedded NUL in Shell link",
        ));
    }
    units.push(0);
    Ok(units)
}

pub(super) fn description(file: &Path) -> io::Result<String> {
    let name = wide(file.as_os_str())?;
    with_link(|link, shell, persist, storage| {
        let mut text = [0u16; 256];
        // SAFETY: name is NUL terminated. The writable buffer has the
        // passed capacity in UTF-16 code units and outlives the call.
        unsafe {
            status((storage.load)(persist, name.as_ptr(), STGM_READ))?;
            status((shell.get_description)(
                link,
                text.as_mut_ptr(),
                text.len() as i32,
            ))?;
        }
        let len = text.iter().position(|c| *c == 0).unwrap_or(text.len());
        String::from_utf16(&text[..len]).map_err(io::Error::other)
    })
}

pub(super) fn save(
    file: &Path,
    target: &Path,
    description: &str,
    arguments: &[u16],
) -> io::Result<()> {
    let name = wide(file.as_os_str())?;
    let program = wide(target.as_os_str())?;
    let label = wide(OsStr::new(description))?;
    if arguments.last() != Some(&0) || arguments[..arguments.len() - 1].contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid Shell link arguments",
        ));
    }
    // SAFETY: All four UTF-16 strings are terminated and remain live
    // until the Shell finishes saving the link.
    with_link(|link, shell, persist, storage| unsafe {
        status((shell.set_path)(link, program.as_ptr()))?;
        status((shell.set_description)(link, label.as_ptr()))?;
        status((shell.set_arguments)(link, arguments.as_ptr()))?;
        status((storage.save)(persist, name.as_ptr(), 1))
    })
}

// A standalone Windows test compiles this module without a timer runtime.
// Only use the test's scratch directory. Never install or execute a link.
#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        env, fs,
        mem::{offset_of, size_of},
    };

    #[test]
    fn shell_layout() {
        let width = size_of::<Raw>();
        assert_eq!(offset_of!(Link, get_description), 6 * width);
        assert_eq!(offset_of!(Link, set_description), 7 * width);
        assert_eq!(offset_of!(Link, set_arguments), 11 * width);
        assert_eq!(offset_of!(Link, set_path), 20 * width);
        assert_eq!(offset_of!(File, load), 5 * width);
        assert_eq!(offset_of!(File, save), 6 * width);
    }

    #[test]
    fn round_trip() -> io::Result<()> {
        struct Scratch(std::path::PathBuf);
        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = fs::remove_file(self.0.join("sample Ω.lnk"));
                let _ = fs::remove_dir(&self.0);
            }
        }
        let folder = env::temp_dir().join(format!("rustv-shell-test-{}", std::process::id()));
        fs::create_dir(&folder)?;
        let scratch = Scratch(folder);
        let file = scratch.0.join("sample Ω.lnk");
        assert!(!file.exists());
        let target = env::current_exe()?;
        let label = "RustV test Ω";
        let text = r#""two words" "" "path\\" "quote\"""#;
        let arguments = wide(OsStr::new(text))?;
        for invalid in [&[][..], &[1u16][..], &[2, 0, 3, 0][..]] {
            assert!(save(&file, &target, label, invalid).is_err());
        }
        assert!(!file.exists());
        assert!(description(&file).is_err());
        save(&file, &target, label, &arguments)?;
        assert_eq!(description(&file)?, label);
        let name = wide(file.as_os_str())?;
        with_link(|link, shell, persist, storage| {
            let mut units = [0; 256];
            // SAFETY: the path is NUL terminated and the supplied count
            // is the capacity of the live UTF-16 buffer.
            unsafe {
                status((storage.load)(persist, name.as_ptr(), STGM_READ))?;
                status((shell.get_arguments)(
                    link,
                    units.as_mut_ptr(),
                    units.len() as i32,
                ))?;
            }
            assert_eq!(&units[..arguments.len()], arguments.as_slice());
            Ok(())
        })?;
        fs::remove_file(file)
    }
}
