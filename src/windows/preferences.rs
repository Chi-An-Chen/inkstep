//! Per-user options. Only explicit changes write to the registry.
use inkstep_core::{
    FADE_LONG, FADE_SHORT, NO_CIRCLE, NO_EDGE, NO_PET, NO_ROLL, NO_SHAKE, NO_TAP, RESPONSE_SNAPPY,
    RESPONSE_SOFT,
};
use std::collections::BTreeSet;

pub(super) struct Preferences {
    pub size: u32,
    pub playful: bool,
    pub tuning: u32,
    pub limit60: bool,
    pub excluded: BTreeSet<String>,
}

pub(super) const RESPONSE: u32 = RESPONSE_SOFT | RESPONSE_SNAPPY;
pub(super) const FADE: u32 = FADE_SHORT | FADE_LONG;

// Persist only user choices, never transient pause, display or input flags.
fn tuning(value: u32) -> u32 {
    let mut result = value & (NO_PET | NO_TAP | NO_ROLL | NO_CIRCLE | NO_SHAKE | NO_EDGE);
    for field in [RESPONSE, FADE] {
        if value & field != field {
            result |= value & field;
        }
    }
    result
}

// Bound allocation even if another application supplied malformed registry data.
const MAX_UNITS: usize = 32 * 1024;

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
        && name.encode_utf16().count() <= 255
}

pub(super) fn process_name(path: &[u16]) -> Option<String> {
    let leaf = path
        .rsplit(|&ch| ch == b'\\' as u16 || ch == b'/' as u16)
        .next()?;
    let name = String::from_utf16(leaf).ok()?.to_lowercase();
    valid_name(&name).then_some(name)
}

fn decode_names(data: &[u16]) -> BTreeSet<String> {
    if !data.ends_with(&[0, 0]) {
        return BTreeSet::new();
    }
    data.split(|&unit| unit == 0)
        .take_while(|name| !name.is_empty())
        .filter_map(|name| String::from_utf16(name).ok())
        .map(|name| name.to_lowercase())
        .filter(|name| valid_name(name))
        .collect()
}

fn encode_names(names: &BTreeSet<String>) -> Option<Vec<u16>> {
    let mut data = Vec::new();
    for name in names {
        if !valid_name(name) {
            return None;
        }
        data.extend(name.encode_utf16());
        data.push(0);
        if data.len() >= MAX_UNITS {
            return None;
        }
    }
    // REG_MULTI_SZ includes a second NUL, even for an empty list.
    if data.is_empty() {
        data.push(0);
    }
    data.push(0);
    Some(data)
}

#[cfg(windows)]
mod registry {
    use super::*;
    use std::mem::size_of_val;
    use std::ptr::null_mut;
    use windows_sys::core::{w, PCWSTR};
    use windows_sys::Win32::{Foundation::ERROR_SUCCESS, System::Registry::*};

    const KEY: PCWSTR = w!("Software\\Inkstep");
    const SIZE: PCWSTR = w!("Size");
    const PLAYFUL: PCWSTR = w!("Playful");
    const TUNING: PCWSTR = w!("Tuning");
    const LIMIT60: PCWSTR = w!("LimitTo60");
    const EXCLUDED: PCWSTR = w!("ExcludedApps");

    unsafe fn read_dword(name: PCWSTR) -> Option<u32> {
        let mut value = 0u32;
        let mut bytes = size_of_val(&value) as u32;
        let result = RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            name,
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut value).cast(),
            &mut bytes,
        );
        (result == ERROR_SUCCESS && bytes == 4).then_some(value)
    }

    unsafe fn write_dword(name: PCWSTR, value: u32) -> bool {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            name,
            REG_DWORD,
            (&raw const value).cast(),
            4,
        ) == ERROR_SUCCESS
    }

    impl Preferences {
        pub unsafe fn load() -> Self {
            let mut data = vec![0u16; MAX_UNITS];
            let mut bytes = size_of_val(data.as_slice()) as u32;
            let result = RegGetValueW(
                HKEY_CURRENT_USER,
                KEY,
                EXCLUDED,
                RRF_RT_REG_MULTI_SZ,
                null_mut(),
                data.as_mut_ptr().cast(),
                &mut bytes,
            );
            let excluded = if result == ERROR_SUCCESS && bytes % 2 == 0 {
                decode_names(&data[..bytes as usize / 2])
            } else {
                BTreeSet::new()
            };
            Self {
                size: read_dword(SIZE).filter(|&n| n <= 2).unwrap_or(1),
                playful: read_dword(PLAYFUL) == Some(1),
                tuning: tuning(read_dword(TUNING).unwrap_or(0)),
                limit60: read_dword(LIMIT60) == Some(1),
                excluded,
            }
        }

        pub unsafe fn set_size(&mut self, size: u32) -> bool {
            self.size = size;
            write_dword(SIZE, size)
        }

        pub unsafe fn set_playful(&mut self, playful: bool) -> bool {
            self.playful = playful;
            write_dword(PLAYFUL, u32::from(playful))
        }

        pub unsafe fn set_tuning(&mut self, value: u32) -> bool {
            self.tuning = tuning(value);
            write_dword(TUNING, self.tuning)
        }

        pub unsafe fn set_limit60(&mut self, limit: bool) -> bool {
            self.limit60 = limit;
            write_dword(LIMIT60, u32::from(limit))
        }

        pub unsafe fn reset_behavior(&mut self) -> bool {
            // Attempt every write, even if one fails. Keep exclusions.
            self.set_playful(false)
                & self.set_size(1)
                & self.set_tuning(0)
                & self.set_limit60(false)
        }

        pub unsafe fn toggle_exclusion(&mut self, name: String) -> bool {
            if !self.excluded.remove(&name) {
                self.excluded.insert(name);
            }
            let Some(data) = encode_names(&self.excluded) else {
                return false;
            };
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                KEY,
                EXCLUDED,
                REG_MULTI_SZ,
                data.as_ptr().cast(),
                size_of_val(data.as_slice()) as u32,
            ) == ERROR_SUCCESS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuning_sanitizes_registry_noise_without_resetting_other_choices() {
        let flags = RESPONSE_SNAPPY | FADE_SHORT | NO_TAP | NO_EDGE;
        assert_eq!(tuning(flags), flags);
        assert_eq!(tuning(flags | FADE_LONG), flags & !FADE);
        assert_eq!(tuning(flags | RESPONSE_SOFT), flags & !RESPONSE);
        assert_eq!(
            tuning(flags | inkstep_core::FAST_120 | inkstep_core::PAUSED | 1 << 31),
            flags
        );
    }

    #[test]
    fn process_identity_retains_only_a_normalized_basename() {
        for path in [
            r"C:\Program Files\Tools\A&B.EXE",
            r"\\host\share\A&B.exe",
            "a&b.exe",
        ] {
            let units: Vec<_> = path.encode_utf16().collect();
            assert_eq!(process_name(&units).as_deref(), Some("a&b.exe"));
        }
        assert!(process_name(&[]).is_none());
        assert!(process_name(&[0xd800]).is_none());
    }

    #[test]
    fn names_round_trip_with_empty_list_and_unicode() {
        assert_eq!(encode_names(&BTreeSet::new()).unwrap(), [0, 0]);
        let names = BTreeSet::from(["browser.exe".into(), "筆記 📘.exe".into()]);
        let encoded = encode_names(&names).unwrap();
        assert!(encoded.ends_with(&[0, 0]));
        assert_eq!(decode_names(&encoded), names);
    }

    #[test]
    fn ignore_paths_bad_unicode_duplicates_and_truncated_lists() {
        let mut data: Vec<_> = "C:\\editor.exe\0Browser.EXE\0browser.exe\0"
            .encode_utf16()
            .collect();
        data.extend([0xd800, 0, 0]);
        assert_eq!(decode_names(&data), BTreeSet::from(["browser.exe".into()]));
        data.pop();
        assert!(decode_names(&data).is_empty());
        for name in ["", "/tmp/app", "app\t.exe", "a\0b", "C:\\app.exe"] {
            assert!(encode_names(&BTreeSet::from([name.to_owned()])).is_none());
        }
    }
}
