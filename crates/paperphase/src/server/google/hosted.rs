//! The shared client stays on the public service. The Pi owns PKCE and tokens.
use super::*;

pub(super) fn opaque(value: &str, prefix: &str) -> bool {
    value.strip_prefix(prefix).is_some_and(|s| {
        s.len() == 43
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })
}
impl Service {
    fn hosted_request(&self, path: &str, body: &Value, capability: Option<&str>) -> Result<Value> {
        let mut request = self
            .client
            .post(format!("{}/oauth/google/{path}", self.endpoints.broker))
            .timeout(Duration::from_secs(10))
            .header("content-type", "application/json")
            .body(serde_json::to_vec(body)?);
        if let Some(capability) = capability {
            request = request.bearer_auth(capability);
        }
        let response = request.send().map_err(|_| {
            anyhow::anyhow!("Google connection service is unavailable; try again later")
        })?;
        let status = response.status();
        let mut bytes = Vec::new();
        response.take(32769).read_to_end(&mut bytes).map_err(|_| {
            anyhow::anyhow!("Google connection service is unavailable; try again later")
        })?;
        ensure!(
            bytes.len() <= 32768,
            "Google connection service is unavailable; try again later"
        );
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| {
            anyhow::anyhow!("Google connection service is unavailable; try again later")
        })?;
        if !status.is_success() {
            bail!(match value["error"].as_str() {
                Some("expired_session" | "invalid_session") => "Account-linking session expired",
                Some("permissions_missing") => "Both read-only Calendar permissions are required",
                Some("offline_access_missing") =>
                    "Google did not grant offline access; reconnect and consent again",
                Some("reconnect_required") =>
                    "Google authorisation expired or was revoked; reconnect this account",
                Some("service_configuration") =>
                    "Google connection service needs attention; try again later",
                _ => "Google connection service is unavailable; try again later",
            });
        }
        Ok(value)
    }
    pub(super) fn hosted_tokens(
        &self,
        path: &str,
        body: &Value,
        capability: Option<&str>,
    ) -> Result<Tokens> {
        let tokens: Tokens = serde_json::from_value(self.hosted_request(path, body, capability)?)
            .map_err(|_| {
            anyhow::anyhow!("Google connection service is unavailable; try again later")
        })?;
        tokens.validate()?;
        ensure!(
            tokens
                .refresh_proof
                .as_ref()
                .is_some_and(|p| clean(p, 2048) && p.starts_with("prf1."))
                && tokens.refresh_token.is_some(),
            "Google connection service is unavailable; try again later"
        );
        Ok(tokens)
    }
    pub(super) fn begin_link(
        &self,
        label: &str,
        return_to: &str,
        mode: Option<&str>,
        account_id: Option<&str>,
    ) -> Result<String> {
        let hosted = {
            let inner = self
                .inner
                .lock()
                .map_err(|_| anyhow::anyhow!("Account store unavailable"))?;
            if let Some(id) = account_id {
                inner
                    .saved
                    .accounts
                    .get(id)
                    .context("Google account not found")?
                    .refresh_proof
                    .is_some()
            } else {
                match mode {
                    Some("shared") => true,
                    Some("private") => false,
                    None => inner.saved.config.is_none(), // Preserve older editors using a private client.
                    _ => bail!("Choose a supported Google connection method"),
                }
            }
        };
        if !hosted {
            let url = self.begin(label, return_to)?;
            if let Some(id) = account_id {
                let state = url::Url::parse(&url)?
                    .query_pairs()
                    .find(|(k, _)| k == "state")
                    .context("Missing account-linking state")?
                    .1
                    .into_owned();
                self.inner
                    .lock()
                    .map_err(|_| anyhow::anyhow!("Account store unavailable"))?
                    .pending
                    .get_mut(&state)
                    .context("Account-linking session expired")?
                    .account_id = Some(id.into());
            }
            return Ok(url);
        }
        let label = label.trim();
        ensure!(
            label.is_empty() || clean(label, 128),
            "Use an account name of at most 128 characters"
        );
        {
            let mut inner = self
                .inner
                .lock()
                .map_err(|_| anyhow::anyhow!("Account store unavailable"))?;
            inner.pending.retain(|_, p| p.expires_at > now());
            ensure!(
                inner.pending.len() < 8,
                "Too many account-linking windows are open; wait or finish an existing one"
            );
        }
        let verifier = random()?;
        let value = self.hosted_request(
            "begin",
            &json!({"return_to":return_to,"code_challenge":challenge(&verifier)}),
            None,
        )?;
        let state = value["state"]
            .as_str()
            .filter(|s| opaque(s, "ppg1_"))
            .context("Invalid Google connection response")?;
        let capability = value["capability"]
            .as_str()
            .filter(|s| opaque(s, "ppc1_"))
            .context("Invalid Google connection response")?;
        let expires = value["expires_in"]
            .as_u64()
            .filter(|n| (1..=600).contains(n))
            .context("Invalid Google connection response")?;
        let auth = value["url"]
            .as_str()
            .filter(|s| s.len() <= 8192)
            .context("Invalid Google connection response")?;
        let url = url::Url::parse(auth).context("Invalid Google connection response")?;
        let params: BTreeMap<_, _> = url.query_pairs().into_owned().collect();
        ensure!(
            value["protocol"] == 1
                && url.scheme() == "https"
                && url.host_str() == Some("accounts.google.com")
                && url.port().is_none()
                && url.path() == "/o/oauth2/v2/auth"
                && url.username().is_empty()
                && url.password().is_none()
                && url.fragment().is_none()
                && url.query_pairs().count() == params.len(),
            "Invalid Google connection response"
        );
        ensure!(
            params.get("state").is_some_and(|v| v == state)
                && params
                    .get("code_challenge")
                    .is_some_and(|v| v == &challenge(&verifier))
                && params
                    .get("code_challenge_method")
                    .is_some_and(|v| v == "S256")
                && params
                    .get("redirect_uri")
                    .is_some_and(|v| v == DEFAULT_REDIRECT)
                && params.get("response_type").is_some_and(|v| v == "code")
                && params
                    .get("scope")
                    .is_some_and(|v| v.split_whitespace().count() == SCOPES.len()
                        && SCOPES.iter().all(|s| v.split_whitespace().any(|v| v == *s))),
            "Invalid Google connection response"
        );
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| anyhow::anyhow!("Account store unavailable"))?;
        ensure!(
            inner.pending.len() < 8 && !inner.pending.contains_key(state),
            "Too many account-linking windows are open; wait or finish an existing one"
        );
        inner.pending.insert(
            state.into(),
            Pending {
                verifier,
                label: label.into(),
                return_to: return_to.into(),
                expires_at: now() + expires,
                auth: PendingAuth::Hosted {
                    capability: capability.into(),
                },
                account_id: account_id.map(str::to_owned),
            },
        );
        inner.last_link_error = None;
        Ok(auth.into())
    }
}
