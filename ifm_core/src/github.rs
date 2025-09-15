#[cfg(feature = "github")]
pub mod github {
    use crate::{AuthCode, IfmError, OAuthConfig};
    use reqwest::Client;
    use serde::{Deserialize, Serialize};
    use serde_json::Value;

    #[derive(Debug, Serialize, Deserialize)]
    pub struct GitHubTokenResponse {
        access_token: String,
        scope: String,
        token_type: String,
    }
    #[derive(Debug, Serialize, Deserialize)]
    pub struct GitHubUserInfo {
        id: i64,
        login: String,
        email: Option<String>,
        name: Option<String>,
    }

    pub async fn callback(auth_code: &AuthCode, settings: &OAuthConfig) -> Result<Value, IfmError> {
        let client_id = settings.github_client_id.as_ref().unwrap();
        let client_secret = settings.github_client_secret.as_ref().unwrap();
        let redirect_uri = settings.github_redirect_uri.as_ref().unwrap();
        let token_url = "https://github.com/login/oauth/access_token";
        let userinfo_url = "https://api.github.com/user";

        if auth_code.state.is_none() {
            return Err(IfmError::AuthorizationError(
                "missing state attribute in the request".to_string(),
            ));
        }

        let client = Client::new();
        let response = client
            .post(token_url)
            .form(&[
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("code", &auth_code.code),
                ("redirect_uri", redirect_uri),
                ("state", &auth_code.state.clone().unwrap()),
            ])
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| IfmError::ResponseError(format!("Failed to connect to GitHub: {}", e)))?;
        if !response.status().is_success() {
            let body = response.bytes().await.map_err(|e| {
                IfmError::TokenParseError(format!(
                    "Failed to get access token from GitHub: {:?}",
                    e
                ))
            })?;
            println!("GitHub token exchange failed: {:?}", body);
            return Err(IfmError::ResponseError(
                "Failed to exchange authorization code with GitHub".to_string(),
            ));
        }

        let token_response = response.json::<GitHubTokenResponse>().await.map_err(|e| {
            IfmError::TokenParseError(format!("Failed to parse GitHub token response: {}", e))
        })?;
        let access_token = &token_response.access_token;
        let userinfo_response = client
            .get(userinfo_url)
            .bearer_auth(access_token)
            .header("Accept", "application/json")
            .header("User-Agent", "ByteWelle-OAuth-Client")
            .send()
            .await
            .map_err(|e| {
                IfmError::ResponseError(format!("Failed to fetch user info from GitHub: {}", e))
            })?;
        if !userinfo_response.status().is_success() {
            let body = userinfo_response.bytes().await.map_err(|e| {
                IfmError::TokenParseError(format!("Failed to get user info: {:?}", e))
            })?;
            println!("GitHub userinfo fetch failed: {:?}", body);
            return Err(IfmError::ResponseError(
                "Failed to fetch user information from GitHub".to_string(),
            ));
        }

        let github_userinfo = userinfo_response
            .json::<GitHubUserInfo>()
            .await
            .map_err(|e| {
                IfmError::TokenParseError(format!("Failed to parse GitHub userinfo: {}", e))
            })?;

        Ok(serde_json::json!({
            "message": "GitHub authentication successful!",
            "profile": github_userinfo,
            "access_token": access_token,
        }))
    }
}
