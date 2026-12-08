//! Mixpanel browser snippet for Laravel for Rust, configured from the database.
//!
//! [`MixpanelSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `mixpanel` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

use serde_json::{Map, Value, json};

/// The `mixpanel` settings group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MixpanelSettings {
    /// Project token. Empty = no script.
    pub project_token: Option<String>,
    pub api_host: Option<String>,
    /// Self-hosted library URL (`MIXPANEL_CUSTOM_LIB_URL`).
    pub custom_lib_url: Option<String>,
    pub debug: bool,
    pub autocapture: bool,
    /// `"true"`, `"false"`, `"url-with-path"`, ...
    pub track_pageview: String,
    pub persistence: String,
    pub cookie_expiration: i64,
    pub secure_cookie: bool,
    pub cross_subdomain_cookie: bool,
    pub ip: bool,
    /// Comma-separated property names.
    pub property_blacklist: Option<String>,
    pub opt_out_tracking_by_default: bool,
    pub stop_utm_persistence: bool,
    /// Clamped to 0..=100.
    pub record_sessions_percent: i64,
    pub record_heatmap_data: bool,
}

impl Default for MixpanelSettings {
    fn default() -> Self {
        Self {
            project_token: None,
            api_host: None,
            custom_lib_url: None,
            debug: false,
            autocapture: true,
            track_pageview: "true".into(),
            persistence: "cookie".into(),
            cookie_expiration: 365,
            secure_cookie: false,
            cross_subdomain_cookie: true,
            ip: true,
            property_blacklist: None,
            opt_out_tracking_by_default: false,
            stop_utm_persistence: false,
            record_sessions_percent: 0,
            record_heatmap_data: false,
        }
    }
}

impl Settings for MixpanelSettings {
    const GROUP: &'static str = "mixpanel";
}

impl MixpanelSettings {
    /// The `mixpanel.init` config object.
    #[must_use]
    pub fn to_js_config(&self) -> Map<String, Value> {
        let mut config = Map::new();
        if let Some(host) = self.api_host.as_deref().filter(|host| !host.is_empty()) {
            config.insert("api_host".into(), json!(host));
        }
        config.insert("debug".into(), json!(self.debug));
        config.insert("autocapture".into(), json!(self.autocapture));
        config.insert(
            "track_pageview".into(),
            match self.track_pageview.as_str() {
                "true" => json!(true),
                "false" => json!(false),
                other => json!(other),
            },
        );
        config.insert("persistence".into(), json!(self.persistence));
        config.insert("cookie_expiration".into(), json!(self.cookie_expiration));
        config.insert("secure_cookie".into(), json!(self.secure_cookie));
        config.insert(
            "cross_subdomain_cookie".into(),
            json!(self.cross_subdomain_cookie),
        );
        config.insert("ip".into(), json!(self.ip));
        if let Some(list) = self
            .property_blacklist
            .as_deref()
            .filter(|list| !list.is_empty())
        {
            let names: Vec<&str> = list.split(',').map(str::trim).collect();
            config.insert("property_blacklist".into(), json!(names));
        }
        config.insert(
            "opt_out_tracking_by_default".into(),
            json!(self.opt_out_tracking_by_default),
        );
        config.insert(
            "stop_utm_persistence".into(),
            json!(self.stop_utm_persistence),
        );
        config.insert(
            "record_sessions_percent".into(),
            json!(self.record_sessions_percent.clamp(0, 100)),
        );
        config.insert(
            "record_heatmap_data".into(),
            json!(self.record_heatmap_data),
        );
        config
    }
}

const SNIPPET: &str = r#"(function(f,b){if(!b.__SV){var e,g,i,h;window.mixpanel=b;b._i=[];b.init=function(e,f,c){function g(a,d){var b=d.split(".");2==b.length&&(a=a[b[0]],d=b[1]);a[d]=function(){a.push([d].concat(Array.prototype.slice.call(arguments,0)))}}var a=b;"undefined"!==typeof c?a=b[c]=[]:c="mixpanel";a.people=a.people||[];a.toString=function(a){var d="mixpanel";"mixpanel"!==c&&(d+="."+c);a||(d+=" (stub)");return d};a.people.toString=function(){return a.toString(1)+".people (stub)"};i="disable time_event track track_pageview track_links track_forms track_with_groups add_group set_group remove_group register register_once alias unregister identify name_tag set_config reset opt_in_tracking opt_out_tracking has_opted_in_tracking has_opted_out_tracking clear_opt_in_out_tracking start_batch_senders people.set people.set_once people.unset people.increment people.append people.union people.track_charge people.clear_charges people.delete_user people.remove".split(" ");for(h=0;h<i.length;h++)g(a,i[h]);var j="set set_once union unset remove delete".split(" ");a.get_group=function(){function b(c){d[c]=function(){call2_args=arguments;call2=[c].concat(Array.prototype.slice.call(call2_args,0));a.push([e,call2])}}for(var d={},e=["get_group"].concat(Array.prototype.slice.call(arguments,0)),c=0;c<j.length;c++)b(j[c]);return d};b._i.push([e,f,c])};b.__SV=1.2;e=f.createElement("script");e.type="text/javascript";e.async=!0;e.src="undefined"!==typeof MIXPANEL_CUSTOM_LIB_URL?MIXPANEL_CUSTOM_LIB_URL:"file:"===f.location.protocol&&"//cdn.mxpnl.com/libs/mixpanel-2-latest.min.js".match(/^\/\///)?"https://cdn.mxpnl.com/libs/mixpanel-2-latest.min.js":"//cdn.mxpnl.com/libs/mixpanel-2-latest.min.js";g=f.getElementsByTagName("script")[0];g.parentNode.insertBefore(e,g)}})(document,window.mixpanel||[]);"#;

/// The Mixpanel loader and `mixpanel.init(...)`, or `""` without a project token.
#[must_use]
pub fn script(settings: &MixpanelSettings, nonce: Option<&str>) -> String {
    let Some(token) = settings
        .project_token
        .as_deref()
        .filter(|token| !token.is_empty())
    else {
        return String::new();
    };
    let nonce = nonce_attribute(nonce);
    let mut html = String::new();
    if let Some(url) = settings
        .custom_lib_url
        .as_deref()
        .filter(|url| !url.is_empty())
    {
        html.push_str(&format!(
            "<script{nonce}>\n    var MIXPANEL_CUSTOM_LIB_URL = {};\n</script>\n",
            js(url)
        ));
    }
    html.push_str(&format!(
        "<script{nonce}>\n    {SNIPPET}\n</script>\n<script{nonce}>\n    mixpanel.init({}, {});\n</script>",
        js(token),
        js(settings.to_js_config())
    ));
    html
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<MixpanelSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
