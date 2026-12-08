![Laravel Rust Mixpanel](banners/laravel-rust-mixpanel.png)

# Laravel Rust Mixpanel

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-mixpanel?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-mixpanel/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-mixpanel/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-mixpanel/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-mixpanel?style=flat-square)](LICENSE.md)

[Mixpanel browser snippet](https://mixpanel.com) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-mixpanel](https://github.com/jeffersongoncalves/laravel-mixpanel). The settings live in the same `settings` rows (group `mixpanel`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-mixpanel = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_mixpanel::MixpanelSettings;

laravel_rust_settings::save(&MixpanelSettings {
    project_token: Some("abc123".into()),
    ..MixpanelSettings::default()
})
.await?;

// in your layout's <head>; "" without a token
let mixpanel = laravel_rust_mixpanel::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

For server-side tracking and the Mixpanel APIs, see [laravel-rust-mixpanel-api](https://github.com/jeffersongoncalves/laravel-rust-mixpanel-api).

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `project_token` | `None` | Project token. Empty renders nothing. |
| `api_host` | `None` | e.g. `https://api-eu.mixpanel.com`. |
| `custom_lib_url` | `None` | Self-hosted library (`MIXPANEL_CUSTOM_LIB_URL`). |
| `debug` | `false` |  |
| `autocapture` | `true` |  |
| `track_pageview` | `"true"` | `"true"`/`"false"` become booleans, other values pass through (`url-with-path`). |
| `persistence` | `"cookie"` | `cookie` or `localStorage`. |
| `cookie_expiration` | `365` | Days. |
| `secure_cookie` | `false` |  |
| `cross_subdomain_cookie` | `true` |  |
| `ip` | `true` |  |
| `property_blacklist` | `None` | Comma-separated property names. |
| `opt_out_tracking_by_default` | `false` |  |
| `stop_utm_persistence` | `false` |  |
| `record_sessions_percent` | `0` | Session replay sampling, clamped to 0-100. |
| `record_heatmap_data` | `false` |  |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
