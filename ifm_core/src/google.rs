#[cfg(feature = "google")]
pub mod google {
    use crate::{AuthCode, IfmError, OAuthConfig};
    use reqwest::Client;
    use serde::{Deserialize, Serialize};
    use serde_json::Value;

    #[derive(Debug, Serialize, Deserialize)]
    pub struct GoogleTokenResponse {
        access_token: String,
        expires_in: u64,
        refresh_token: Option<String>,
        scope: String,
        token_type: String,
    }
    #[derive(Debug, Serialize, Deserialize)]
    pub struct GoogleUserInfo {
        sub: String,
        email: Option<String>,
        name: Option<String>,
        given_name: Option<String>,
        family_name: Option<String>,
        picture: Option<String>,
        locale: Option<String>,
        email_verified: Option<bool>,
    }

    pub async fn callback(auth_code: &AuthCode, settings: &OAuthConfig) -> Result<Value, IfmError> {
        let client_id = settings.google_client_id.as_ref().unwrap();
        let client_secret = settings.google_client_secret.as_ref().unwrap();
        let redirect_uri = settings.google_redirect_uri.as_ref().unwrap();
        let token_url = "https://oauth2.googleapis.com/token";
        let userinfo_url = "https://www.googleapis.com/oauth2/v3/userinfo";

        if auth_code.state.is_none() {
            return Err(IfmError::AuthorizationError(
                "missing state attribute in the request".to_string(),
            ));
        }

        let client = Client::new();
        let response = client
            .post(token_url)
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", &auth_code.code),
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("redirect_uri", redirect_uri),
                ("state", &auth_code.state.clone().unwrap()),
            ])
            .send()
            .await
            .map_err(|e| IfmError::ResponseError(format!("Failed to connect to Google: {}", e)))?;

        if !response.status().is_success() {
            let body = response.bytes().await.map_err(|e| {
                IfmError::AccessTokenError(format!(
                    "Failed to get access token from Google: {:?}",
                    e
                ))
            })?;
            println!("Google token exchange failed: {:?}", body);
            return Err(IfmError::AccessTokenError(
                "Failed to exchange authorization code with Google".to_string(),
            ));
        }

        let token_response = response.json::<GoogleTokenResponse>().await.map_err(|e| {
            IfmError::TokenParseError(format!("Failed to parse Google token response: {}", e))
        })?;
        let access_token = &token_response.access_token;
        let userinfo_response = client
            .get(userinfo_url)
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|e| {
                IfmError::ResponseError(format!("Failed to fetch user info from Google: {}", e))
            })?;
        if userinfo_response.status().is_success() {
            let body_bytes = userinfo_response.bytes().await.map_err(|e| {
                IfmError::TokenParseError(format!("Failed to read userinfo response body: {}", e))
            })?;
            let google_userinfo =
                serde_json::from_slice::<GoogleUserInfo>(&body_bytes).map_err(|e| {
                    IfmError::TokenValidationError(format!(
                        "Failed to parse Google userinfo: {}",
                        e
                    ))
                })?;

            Ok(serde_json::json!({
                "message": "Google authentication successful!",
                "profile": google_userinfo,
                "access_token": access_token,
                "refresh_token": token_response.refresh_token,
            }))
        } else {
            return Err(IfmError::AccessTokenError(
                "Failed to fetch user information from Google".to_string(),
            ));
        }
    }
}
