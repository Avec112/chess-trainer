//! The region of the operating system, which decides how dates, times and numbers
//! are written and which day a week begins on.

/// Two letters or three digits, such as `NO` or `150`. `None` if the system has none.
#[tauri::command]
pub fn system_region() -> Option<String> {
    region_of(&system_locale()?)
}

/// From `nb_NO.UTF-8`, `nb-NO`, `zh-Hant-TW` or `en_GB@rg=nozzzz`.
fn region_of(locale: &str) -> Option<String> {
    let is_region = |part: &str| match part.len() {
        2 => part.bytes().all(|byte| byte.is_ascii_alphabetic()),
        3 => part.bytes().all(|byte| byte.is_ascii_digit()),
        _ => false,
    };
    let (name, extras) = locale.split_once('@').unwrap_or((locale, ""));
    // macOS says so when the region is not that of the language.
    let chosen = extras
        .split(';')
        .find_map(|extra| extra.strip_prefix("rg=")?.strip_suffix("zzzz"));
    let name = name.split('.').next().unwrap_or_default();
    chosen
        .into_iter()
        .chain(name.split(['_', '-']).skip(1))
        .find(|part| is_region(part))
        .map(str::to_ascii_uppercase)
}

#[cfg(target_os = "windows")]
fn system_locale() -> Option<String> {
    use windows_sys::Win32::{
        Globalization::GetUserDefaultLocaleName, System::SystemServices::LOCALE_NAME_MAX_LENGTH,
    };

    let mut name = [0; LOCALE_NAME_MAX_LENGTH as usize];
    // SAFETY: the buffer is as long as it is said to be.
    let length =
        unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), LOCALE_NAME_MAX_LENGTH as i32) };
    // The length counts the zero at the end, and is 0 if it failed.
    let length = usize::try_from(length).ok()?.checked_sub(1)?;
    String::from_utf16(&name[..length]).ok()
}

#[cfg(target_os = "macos")]
fn system_locale() -> Option<String> {
    let locale = objc2_foundation::NSLocale::currentLocale();
    Some(locale.localeIdentifier().to_string())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn system_locale() -> Option<String> {
    ["LC_ALL", "LC_TIME", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|locale| !locale.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_region_is_read_from_every_kind_of_name() {
        for (locale, region) in [
            ("nb_NO.UTF-8", Some("NO")),
            ("nb-NO", Some("NO")),
            ("zh-Hant-TW", Some("TW")),
            ("en_GB@rg=nozzzz", Some("NO")),
            ("en_GB@calendar=gregorian;rg=nozzzz", Some("NO")),
            ("ca_ES@valencia", Some("ES")),
            ("es-419", Some("419")),
            ("C.UTF-8", None),
            ("POSIX", None),
            ("nb", None),
            ("", None),
        ] {
            assert_eq!(region_of(locale).as_deref(), region, "{locale}");
        }
    }
}
