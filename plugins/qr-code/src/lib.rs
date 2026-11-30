//! Offline QR encoding. Only the module matrix enters the published dataset.
use base64::{Engine, engine::general_purpose::STANDARD};
use paperphase_plugin_sdk::{Dataset, Field, FieldKind, Publication, SettingsValues};
use qrcodegen::{QrCode, QrCodeEcc, QrSegment};
use serde_json::json;
use std::collections::BTreeMap;

fn wifi_value(value: &str) -> String {
    let mut result = String::new();
    for c in value.chars() {
        if matches!(c, '\\' | ';' | ',' | ':' | '"') {
            result.push('\\');
        }
        result.push(c);
    }
    result
}

pub fn payload(settings: &SettingsValues) -> Result<String, &'static str> {
    let text = |id: &str| settings.get(id).and_then(|v| v.as_str()).unwrap_or("");
    let value = text("content");
    let kind = text("format");
    if kind != "wifi" && (value.trim().is_empty() || value.len() > 512) {
        return Err("Enter between 1 and 512 bytes of QR content.");
    }
    match kind {
        "text" => Ok(value.into()),
        "url" => {
            let url = url::Url::parse(value).map_err(|_| "Enter a complete web address.")?;
            if !matches!(url.scheme(), "http" | "https") || !url.has_host() {
                return Err("Use an http or https web address.");
            }
            Ok(url.into())
        }
        "email" => {
            let (local, domain) = value.split_once('@').ok_or("Enter an email address.")?;
            if local.is_empty()
                || domain.is_empty()
                || domain.contains('@')
                || value.chars().any(|c| {
                    c.is_whitespace() || c.is_control() || matches!(c, '?' | '#' | '%' | ',' | ';')
                })
            {
                return Err("Enter a single email address.");
            }
            Ok(format!("mailto:{value}"))
        }
        "phone" | "sms" => {
            let number: String = value
                .chars()
                .filter(|c| !matches!(c, ' ' | '-' | '(' | ')'))
                .collect();
            let digits = number.strip_prefix('+').unwrap_or(&number);
            if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
                return Err("Enter a phone number with an optional country code.");
            }
            Ok(format!(
                "{}:{number}",
                if kind == "phone" { "tel" } else { "sms" }
            ))
        }
        "wifi" => {
            let ssid = text("ssid");
            let password = text("password");
            if ssid.is_empty() || ssid.len() > 32 {
                return Err("Enter a network name of 1–32 bytes.");
            }
            let auth = match text("security") {
                "open" => "nopass",
                "wpa" if !password.is_empty() && password.len() <= 64 => "WPA",
                _ => return Err("Choose an open network or enter its Wi-Fi password."),
            };
            let mut result = format!("WIFI:T:{auth};S:{};", wifi_value(ssid));
            if auth == "WPA" {
                result.push_str(&format!("P:{};", wifi_value(password)));
            }
            if settings.get("hidden").and_then(|v| v.as_bool()) == Some(true) {
                result.push_str("H:true;");
            }
            result.push(';');
            Ok(result)
        }
        _ => Err("Choose a QR format."),
    }
}

pub fn generate(settings: &SettingsValues) -> Result<Publication, &'static str> {
    let value = payload(settings)?;
    let qr = if value.is_ascii() {
        QrCode::encode_text(&value, QrCodeEcc::Medium)
    } else {
        // Explicit UTF-8 ECI avoids legacy readers guessing another encoding.
        QrCode::encode_segments(
            &[
                QrSegment::make_eci(26),
                QrSegment::make_bytes(value.as_bytes()),
            ],
            QrCodeEcc::Medium,
        )
    }
    .map_err(|_| "QR content is too long.")?;
    let width = qr.size() as usize;
    let mut bits = vec![0u8; (width * width).div_ceil(8)];
    for y in 0..width {
        for x in 0..width {
            if qr.get_module(x as i32, y as i32) {
                let index = y * width + x;
                bits[index / 8] |= 0x80 >> (index % 8);
            }
        }
    }
    Ok(Publication {
        dataset: Dataset {
            schema_version: 1,
            id: "qr".into(),
            fields: vec![Field {
                id: "matrix".into(),
                kind: FieldKind::Text,
                unit: None,
            }],
            rows: vec![BTreeMap::from([(
                "matrix".into(),
                json!(format!("{width}:{}", STANDARD.encode(bits))),
            )])],
        },
        observed_at: None,
        min_poll_secs: None,
        additional_datasets: vec![],
        additional_observed_at: BTreeMap::new(),
    })
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn run() -> i32 {
    let result = paperphase_plugin_sdk::settings()
        .ok()
        .and_then(|s| generate(&s).ok())
        .and_then(|p| paperphase_plugin_sdk::publish_with_metadata(&p).ok());
    if result.is_some() { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings(kind: &str, content: &str) -> SettingsValues {
        BTreeMap::from([
            ("format".into(), json!(kind)),
            ("content".into(), json!(content)),
        ])
    }
    #[test]
    fn supported_payloads_preserve_text_and_normalize_contact_links() {
        for (kind, input, expected) in [
            ("text", "Café\n☕", "Café\n☕"),
            (
                "url",
                "https://example.org/a?b=c",
                "https://example.org/a?b=c",
            ),
            ("email", "hello@example.org", "mailto:hello@example.org"),
            ("phone", "+1 (555) 0100", "tel:+15550100"),
            ("sms", "+1-555-0100", "sms:+15550100"),
        ] {
            assert_eq!(payload(&settings(kind, input)).unwrap(), expected);
            generate(&settings(kind, input))
                .unwrap()
                .validate()
                .unwrap();
        }
        assert!(payload(&settings("url", "ftp://example.org/")).is_err());
        assert!(payload(&settings("phone", "123:456")).is_err());
        assert!(payload(&settings("text", "   ")).is_err());
    }
    #[test]
    fn wifi_escapes_delimiters_and_open_codes_omit_passwords() {
        let mut s = settings("wifi", "");
        s.extend([
            ("ssid".into(), json!("Guest;Net")),
            ("security".into(), json!("wpa")),
            ("password".into(), json!("p:a,s")),
            ("hidden".into(), json!(true)),
        ]);
        assert_eq!(
            payload(&s).unwrap(),
            r"WIFI:T:WPA;S:Guest\;Net;P:p\:a\,s;H:true;;"
        );
        s.insert("security".into(), json!("open"));
        assert_eq!(payload(&s).unwrap(), r"WIFI:T:nopass;S:Guest\;Net;H:true;;");
    }
}
