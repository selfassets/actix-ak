//! Compile-time copies of the resources distributed in `akshare/data`.

/// Return an embedded AkShare data asset by its filename.
pub fn get(name: &str) -> Option<&'static [u8]> {
    match name {
        "calendar.json" => Some(include_bytes!("assets/akshare/calendar.json")),
        "cninfo.js" => Some(include_bytes!("assets/akshare/cninfo.js")),
        "crypto.js" => Some(include_bytes!("assets/akshare/crypto.js")),
        "crypto_info.zip" => Some(include_bytes!("assets/akshare/crypto_info.zip")),
        "interfaces.json" => Some(include_bytes!("assets/akshare/interfaces.json")),
        "jm.js" => Some(include_bytes!("assets/akshare/jm.js")),
        "outcrypto.js" => Some(include_bytes!("assets/akshare/outcrypto.js")),
        "renames.json" => Some(include_bytes!("assets/akshare/renames.json")),
        "ths.js" => Some(include_bytes!("assets/akshare/ths.js")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_copied_akshare_asset_is_embedded() {
        for name in [
            "calendar.json",
            "cninfo.js",
            "crypto.js",
            "crypto_info.zip",
            "interfaces.json",
            "jm.js",
            "outcrypto.js",
            "renames.json",
            "ths.js",
        ] {
            assert!(get(name).is_some(), "missing embedded asset: {name}");
        }
        assert!(get("not-an-akshare-asset").is_none());
    }

    #[test]
    fn embedded_calendar_is_valid_json() {
        let calendar = get("calendar.json").expect("calendar asset");
        serde_json::from_slice::<serde_json::Value>(calendar).expect("valid calendar JSON");
    }
}
