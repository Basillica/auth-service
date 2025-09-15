#[cfg(feature = "facebook")]
pub mod facebook {
    use crate::{IfmError, OAuthConfig};
    use reqwest::{Client, Url};
    use serde::{Deserialize, Serialize};
    use serde_json::Value;

    #[derive(Debug, Deserialize)]
    struct FacebookTokenInfo {
        app_id: String,
        // #[serde(rename = "type")]
        // token_type: String,
        // expires_at: i64,
        is_valid: bool,
        user_id: String,
        // application: String,
        // issued_at: i64,
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct FacebookUserInfo {
        id: String,
        name: String,
        email: Option<String>,
    }

    pub async fn facebook_verify(payload: Value, settings: OAuthConfig) -> Result<Value, IfmError> {
        let access_token = match payload.get("accessToken").and_then(|v| v.as_str()) {
            Some(token) => token,
            None => {
                return Err(IfmError::AccessTokenError(
                    "Missing accessToken".to_string(),
                ))
            }
        };
        let app_id = settings.facebook_app_id.as_ref().unwrap();
        let app_secret = settings.facebook_app_secret.as_ref().unwrap();
        let app_access_token = format!(
            "{app_id}|{app_secret}",
            app_id = app_id,
            app_secret = app_secret
        );
        let verify_url = Url::parse_with_params(
            "https://graph.facebook.com/debug_token",
            &[
                ("input_token", access_token),
                ("access_token", &app_access_token),
            ],
        )
        .unwrap();

        let client = Client::new();
        let verification_response = client.get(verify_url.as_str()).send().await.map_err(|e| {
            IfmError::AccessTokenError(format!("Failed to connect to Facebook: {}", e))
        })?;
        if !verification_response.status().is_success() {
            let body = verification_response.bytes().await.map_err(|e| {
                IfmError::TokenParseError(format!("Failed to verify access token: {:?}", e))
            })?;
            println!("Facebook token verification failed: {:?}", body);
            return Err(IfmError::TokenValidationError(
                "Invalid Facebook access token".to_string(),
            ));
        }
        let verification_result: Value = verification_response.json().await.map_err(|e| {
            IfmError::TokenParseError(format!("Failed to parse verification response: {}", e))
        })?;

        if let Some(data) = verification_result.get("data") {
            if let Ok(token_info) = serde_json::from_value::<FacebookTokenInfo>(data.clone()) {
                if !token_info.is_valid || token_info.app_id != *app_id {
                    return Err(IfmError::TokenValidationError(
                        "Invalid Facebook access token".to_string(),
                    ));
                }
                let user_info_url = Url::parse_with_params(
                    "https://graph.facebook.com/me",
                    &[("fields", "id,name,email"), ("access_token", access_token)],
                )
                .unwrap();
                let user_info_response =
                    client
                        .get(user_info_url.as_str())
                        .send()
                        .await
                        .map_err(|e| {
                            IfmError::ResponseError(format!(
                                "Failed to fetch user info from Facebook: {}",
                                e
                            ))
                        })?;

                if user_info_response.status().is_success() {
                    let facebook_user_info = user_info_response
                        .json::<FacebookUserInfo>()
                        .await
                        .map_err(|e| {
                            IfmError::TokenParseError(format!("Failed to parse user info: {}", e))
                        })?;
                    println!("Facebook User Info: {:?}", facebook_user_info);
                    return Ok(serde_json::json!({
                        "message": "Facebook login successful!",
                        "profile": facebook_user_info,
                        "userId": token_info.user_id,
                    }));
                } else {
                    println!(
                        "Failed to fetch user info from Facebook: {:?}",
                        user_info_response
                    );
                    return Err(IfmError::AuthorizationError(
                        "Failed to fetch user information from Facebook".to_string(),
                    ));
                }
            } else {
                println!("Failed to parse token info: {:?}", data);
                return Err(IfmError::TokenValidationError(
                    "Failed to parse token verification data".to_string(),
                ));
            }
        } else {
            println!(
                "Missing 'data' field in verification response: {:?}",
                verification_result
            );
            return Err(IfmError::AccessTokenError(
                "Invalid verification response format".to_string(),
            ));
        }
    }
}
