use laravel_rust_mixpanel::{MixpanelSettings, script};
use serde_json::json;

fn settings() -> MixpanelSettings {
    MixpanelSettings {
        project_token: Some("tok123".into()),
        ..MixpanelSettings::default()
    }
}

#[test]
fn builds_the_init_config() {
    let mut s = settings();
    s.api_host = Some("https://api-eu.mixpanel.com".into());
    s.track_pageview = "url-with-path".into();
    s.property_blacklist = Some("a, b".into());
    s.record_sessions_percent = 150;
    let config = s.to_js_config();
    assert_eq!(config["api_host"], "https://api-eu.mixpanel.com");
    assert_eq!(config["track_pageview"], "url-with-path");
    assert_eq!(config["property_blacklist"], json!(["a", "b"]));
    assert_eq!(config["record_sessions_percent"], 100);
    assert_eq!(settings().to_js_config()["track_pageview"], true);
    assert!(!settings().to_js_config().contains_key("api_host"));
}

#[test]
fn renders_loader_and_init() {
    let mut s = settings();
    let html = script(&s, Some("n"));
    assert!(html.contains("window.mixpanel=b"));
    assert!(html.contains(r#"mixpanel.init("tok123", {"#));
    assert_eq!(html.matches(r#"<script nonce="n">"#).count(), 2);

    s.custom_lib_url = Some("https://cdn.example.com/mp.js".into());
    assert!(script(&s, None).starts_with(
        "<script>\n    var MIXPANEL_CUSTOM_LIB_URL = \"https://cdn.example.com/mp.js\";"
    ));
    assert_eq!(script(&MixpanelSettings::default(), None), "");
}
