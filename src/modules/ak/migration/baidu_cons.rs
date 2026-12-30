//! 百度地图慧眼-百度迁徙城市和指标映射

use std::collections::HashMap;
use std::sync::OnceLock;

type AreaCodeMap = HashMap<String, (String, String)>;

static AREA_CODES: OnceLock<AreaCodeMap> = OnceLock::new();

fn area_codes() -> &'static AreaCodeMap {
    AREA_CODES.get_or_init(|| {
        serde_json::from_str(include_str!("baidu_area_codes.json"))
            .expect("Baidu migration area mapping must be valid JSON")
    })
}

pub fn get_baidu_migration_code(area: &str) -> Option<(&'static str, &'static str)> {
    let (code, level) = area_codes().get(area)?;
    Some((code.as_str(), level.as_str()))
}

#[cfg(test)]
mod tests {
    use super::get_baidu_migration_code;

    #[test]
    fn resolves_provinces_and_cities_without_fallbacks() {
        assert_eq!(
            get_baidu_migration_code("河北省"),
            Some(("130000", "province"))
        );
        assert_eq!(get_baidu_migration_code("杭州市"), Some(("330100", "city")));
        assert_eq!(
            get_baidu_migration_code("重庆市"),
            Some(("500000", "province"))
        );
        assert_eq!(get_baidu_migration_code("不存在的地区"), None);
    }
}
