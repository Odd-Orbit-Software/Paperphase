//! Preview a Google Web client without echoing or storing its secret.
use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::server) struct Import {
    client_json: Value,
    redirect_uri: Option<String>,
    #[serde(default)]
    save: bool,
}
fn parse(value: &Value, selected: Option<&str>) -> Result<(Config, Vec<String>)> {
    let web = value
        .get("web")
        .and_then(Value::as_object)
        .filter(|_| value.get("installed").is_none())
        .context("Choose the downloaded JSON for a Google Web application client")?;
    let redirects = web
        .get("redirect_uris")
        .and_then(Value::as_array)
        .filter(|v| !v.is_empty() && v.len() <= 32)
        .context("Add an HTTPS callback URL to the Web client before downloading its JSON")?;
    let mut available = Vec::new();
    let mut config = Config {
        client_id: web
            .get("client_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        client_secret: web
            .get("client_secret")
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        redirect_uri: DEFAULT_REDIRECT.into(),
    };
    for redirect in redirects {
        if let Some(redirect) = redirect.as_str() {
            config.redirect_uri = redirect.into();
            if config.validate().is_ok() && !available.contains(&config.redirect_uri) {
                available.push(config.redirect_uri.clone());
            }
        }
    }
    ensure!(
        !available.is_empty(),
        "The Web client needs a valid HTTPS callback URL, client ID and secret"
    );
    let redirect = selected
        .or_else(|| {
            available
                .iter()
                .find(|s| s.as_str() == DEFAULT_REDIRECT)
                .map(String::as_str)
        })
        .unwrap_or(&available[0]);
    ensure!(
        available.iter().any(|s| s == redirect),
        "Choose a callback registered in this client JSON"
    );
    config.redirect_uri = redirect.into();
    config.validate()?;
    Ok((config, available))
}
pub(in crate::server) async fn import(
    State(app): State<Shared>,
    Json(request): Json<Import>,
) -> ApiResult<Json<Value>> {
    let (config, redirects) =
        parse(&request.client_json, request.redirect_uri.as_deref()).map_err(invalid)?;
    let preview = json!({"client_id":config.client_id,"redirect_uri":config.redirect_uri,"redirect_uris":redirects,"client_secret_present":true,"saved":request.save});
    if request.save {
        let google = service(&app)?;
        tokio::task::spawn_blocking(move || google.configure(config))
            .await
            .map_err(internal)?
            .map_err(invalid)?;
    }
    Ok(Json(preview))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_accepts_web_clients_and_only_registered_https_redirects() {
        let value = json!({"web":{"client_id":"fixture.apps.googleusercontent.com","client_secret":"fixture-client-secret","redirect_uris":["http://localhost",DEFAULT_REDIRECT],"token_uri":"https://attacker.example/token"}});
        let (config, redirects) = parse(&value, None).unwrap();
        assert_eq!(config.redirect_uri, DEFAULT_REDIRECT);
        assert_eq!(redirects, [DEFAULT_REDIRECT]);
        assert!(parse(&value, Some("https://attacker.example/callback")).is_err());
        assert!(parse(&json!({"installed":value["web"]}), None).is_err());
        assert!(
            !parse(
                &json!({"web":{"client_secret":"fixture-client-secret"}}),
                None
            )
            .err()
            .unwrap()
            .to_string()
            .contains("fixture-client-secret")
        );
    }
}
