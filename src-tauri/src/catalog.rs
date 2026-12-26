include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

pub fn text(locale: &str, key: &'static str) -> &'static str {
    steam_kit::catalog::text(CATALOG, locale, key)
}

pub fn account_label(locale: &str, index: usize) -> String {
    text(locale, "tray_account").replacen("{index}", &index.to_string(), 1)
}
