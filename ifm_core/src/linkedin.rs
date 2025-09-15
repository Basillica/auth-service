#[cfg(feature = "linkedin")]
pub mod linkedin {
    use crate::{AuthCode, IfmError, OAuthConfig};
    use base64::{engine::general_purpose, Engine as _};
    use flate2::read::DeflateDecoder;
    use jsonwebtoken::{decode, Algorithm, DecodingKey, Header, Validation};
    use reqwest::Client;
    use serde::{Deserialize, Serialize};
    use serde_json;
    use serde_json::Value;
    use std::io::Read;

    #[derive(Debug, Serialize, Deserialize)]
    pub struct AccessTokenResponse {
        access_token: String,
        expires_in: u64,
        id_token: Option<String>,
    }

    #[derive(Debug, Deserialize)]
    pub struct IDTokenClaims {
        iss: String,
        sub: String,
        aud: String,
        iat: u64,
        exp: u64,
        name: Option<String>,
        given_name: Option<String>,
        family_name: Option<String>,
        picture: Option<String>,
        email: Option<String>,
    }

    pub async fn callback(auth_code: &AuthCode, settings: &OAuthConfig) -> Result<Value, IfmError> {
        let client_id = settings.linkedin_client_id.as_ref().unwrap();
        let client_secret = settings.linkedin_client_secret.as_ref().unwrap();
        let redirect_uri = settings.linkedin_redirect_uri.as_ref().unwrap();
        let token_url = "https://www.linkedin.com/oauth/v2/accessToken";

        if auth_code.state.is_none() {
            return Err(IfmError::AuthorizationError(
                "missing state attribute in the request".to_string(),
            ));
        }

        // 1. Exchange the authorization code for an access token and ID token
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
            .map_err(|e| {
                IfmError::AuthorizationError(format!("Failed to connect to LinkedIn: {}", e))
            })?;

        if !response.status().is_success() {
            let body = response.bytes().await.map_err(|e| {
                IfmError::ResponseError(format!("Failed to get access token: {}", e))
            })?;
            return Err(IfmError::ResponseError(format!(
                "LinkedIn token exchange failed: {:?}",
                body
            )));
        }

        let token_response = response.json::<AccessTokenResponse>().await.map_err(|e| {
            IfmError::TokenParseError(format!("Failed to parse access token response: {}", e))
        })?;
        let access_token = &token_response.access_token;
        let mut linkedin_profile_info: Value = serde_json::json!({});

        // 2. Verify and extract information from the ID Token
        if let Some(id_token) = &token_response.id_token {
            match verify_and_decode_id_token(
                id_token,
                "https://www.linkedin.com/oauth/openid/jwks",
                client_id,
            )
            .await
            {
                Ok(claims) => {
                    // Extract relevant information from claims
                    linkedin_profile_info["sub"] = Value::String(claims.sub);
                    linkedin_profile_info["aud"] = Value::String(claims.aud);
                    linkedin_profile_info["iss"] = Value::String(claims.iss);
                    linkedin_profile_info["iat"] = Value::Number(claims.iat.into());
                    linkedin_profile_info["exp"] = Value::Number(claims.exp.into());
                    if let Some(name) = claims.name {
                        linkedin_profile_info["name"] = Value::String(name);
                    }
                    if let Some(given_name) = claims.given_name {
                        linkedin_profile_info["given_name"] = Value::String(given_name);
                    }
                    if let Some(family_name) = claims.family_name {
                        linkedin_profile_info["family_name"] = Value::String(family_name);
                    }
                    if let Some(picture) = claims.picture {
                        linkedin_profile_info["picture"] = Value::String(picture);
                    }
                    if let Some(email) = claims.email {
                        linkedin_profile_info["email"] = Value::String(email);
                    }
                }
                Err(e) => {
                    println!("Failed to verify or decode ID Token: {}", e);
                    // You might still want to proceed with the access token to call the userinfo endpoint
                }
            }
        }

        // 3. Optionally, call the userinfo endpoint for more details or if ID token verification fails
        if linkedin_profile_info.is_null() {
            let userinfo_url = "https://api.linkedin.com/v2/userinfo";
            let userinfo_response = client
                .get(userinfo_url)
                .bearer_auth(access_token)
                .send()
                .await
                .map_err(|e| {
                    IfmError::TokenParseError(format!(
                        "Failed to fetch userinfo from LinkedIn: {}",
                        e
                    ))
                })?;

            if userinfo_response.status().is_success() {
                linkedin_profile_info = userinfo_response.json::<Value>().await.map_err(|e| {
                    IfmError::TokenValidationError(format!(
                        "Failed to parse userinfo response: {}",
                        e
                    ))
                })?;
            } else {
                return Err(IfmError::TokenValidationError(format!(
                    "Failed to get userinfo: {:?}",
                    userinfo_response
                )));
            }
        }

        Ok(serde_json::json!({
            "message": "LinkedIn authentication successful!",
            "profile": linkedin_profile_info,
            "access_token": access_token,
            "id_token_present": token_response.id_token.is_some(),
        }))
    }

    pub async fn verify_and_decode_id_token(
        id_token: &str,
        jwks_uri: &str,
        audience: &str,
    ) -> Result<IDTokenClaims, String> {
        let client = Client::new();
        let expected_issuer = "https://www.linkedin.com/oauth";

        // 1. Fetch JWKS from the provider (same as before)
        // ... (JWKS fetching logic) ...
        let response = client
            .get(jwks_uri)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch JWKS from {}: {}", jwks_uri, e))?;

        if !response.status().is_success() {
            return Err(format!(
                "Failed to fetch JWKS from {}, status: {}",
                jwks_uri,
                response.status()
            ));
        }

        let jwks: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse JWKS JSON from {}: {}", jwks_uri, e))?;

        let keys = jwks["keys"]
            .as_array()
            .ok_or("JWKS does not contain a 'keys' array")?;

        // 2. Prepare the ID token for decoding (handle compression intelligently)
        let parts: Vec<&str> = id_token.split('.').collect();
        if parts.len() != 3 {
            return Err("Invalid ID token format: expected 3 parts separated by dots".to_string());
        }

        let header_b64 = parts[0];
        let payload_b64 = parts[1];
        let signature_b64 = parts[2];

        let header_decoded_bytes = general_purpose::URL_SAFE_NO_PAD
            .decode(header_b64)
            .map_err(|e| format!("Failed to base64url decode header: {}", e))?;

        let header_json: serde_json::Value = serde_json::from_slice(&header_decoded_bytes)
            .map_err(|e| format!("Failed to parse header JSON for 'zip' check: {}", e))?;

        let header: Header = serde_json::from_value(header_json.clone()).map_err(|e| {
            format!(
                "Failed to parse header JSON into jsonwebtoken::Header: {}",
                e
            )
        })?;

        let mut final_payload_b64 = payload_b64.to_string(); // Assume uncompressed by default
        let mut decompression_attempted = false;

        if let Some(zip_val) = header_json.get("zip") {
            if let Some(zip_str) = zip_val.as_str() {
                if zip_str == "RS256" {
                    decompression_attempted = true;
                    let payload_bytes = general_purpose::URL_SAFE_NO_PAD
                        .decode(payload_b64)
                        .map_err(|e| {
                            format!(
                                "Failed to base64url decode payload for decompression: {}",
                                e
                            )
                        })?;

                    let mut decoder = DeflateDecoder::new(&payload_bytes[..]);
                    let mut decompressed_bytes = Vec::new();

                    match decoder.read_to_end(&mut decompressed_bytes) {
                        Ok(_) => {
                            final_payload_b64 =
                                general_purpose::URL_SAFE_NO_PAD.encode(&decompressed_bytes);
                        }
                        Err(e) => {
                            eprintln!("WARNING: Failed to decompress payload using DEFLATE despite 'zip':'RS256' header. Error: {}", e);
                            eprintln!("WARNING: Proceeding with original (uncompressed) payload.");
                            // Keep final_payload_b64 as the original payload_b64.to_string()
                        }
                    }
                } else {
                    println!("DEBUG: 'zip' header found with unknown value: '{}'. Treating as uncompressed.", zip_str);
                }
            } else {
                println!("DEBUG: 'zip' header found but not a string. Treating as uncompressed.");
            }
        } else {
            println!("DEBUG: No 'zip' header found. Treating as uncompressed.");
        }

        let id_token_to_decode = format!("{}.{}.{}", header_b64, final_payload_b64, signature_b64);

        // 3. Iterate through JWKS keys to find a matching one and decode the token (same as before)
        for key in keys {
            // ... (rest of the loop is the same) ...
            if let (Some(kty), Some(kid), Some(n), Some(e)) = (
                key["kty"].as_str(),
                key["kid"].as_str(),
                key["n"].as_str(),
                key["e"].as_str(),
            ) {
                if kty == "RSA" {
                    if header.kid.is_some() && header.kid.as_deref() != Some(kid) {
                        continue;
                    }

                    let decoding_key = DecodingKey::from_rsa_components(n, e).map_err(|err| {
                        format!("Failed to create decoding key from JWK: {}", err)
                    })?;

                    let mut validation = Validation::new(Algorithm::RS256);
                    validation.set_audience(&[audience]);
                    validation.set_issuer(&[expected_issuer]);
                    validation.validate_exp = true;
                    validation.validate_nbf = true;
                    validation.leeway = 60;

                    match decode::<IDTokenClaims>(&id_token_to_decode, &decoding_key, &validation) {
                        Ok(token_data) => {
                            return Ok(token_data.claims);
                        }
                        Err(err) => {
                            match err.kind() {
                                jsonwebtoken::errors::ErrorKind::InvalidSignature => {
                                    continue;
                                }
                                jsonwebtoken::errors::ErrorKind::InvalidIssuer => {
                                    return Err(format!("InvalidIssuer: The 'iss' claim in the token does not match the expected issuer ('{}'). Error: {}", expected_issuer, err));
                                }
                                jsonwebtoken::errors::ErrorKind::InvalidAudience => {
                                    return Err(format!("InvalidAudience: The 'aud' claim in the token does not match the expected audience ('{}'). Error: {}", audience, err));
                                }
                                jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                                    return Err(format!(
                                        "ExpiredSignature: The token has expired. Error: {}",
                                        err
                                    ));
                                }
                                jsonwebtoken::errors::ErrorKind::ImmatureSignature => {
                                    return Err(format!("ImmatureSignature: The token is not yet valid (nbf claim). Error: {}", err));
                                }
                                // Add other specific error kinds if desired, or use a general catch-all
                                _ => {
                                    // For other errors, if we already tried decompression, and it failed,
                                    // we should report the original decompression error if that was the case,
                                    // otherwise report this current JWT error.
                                    if decompression_attempted {
                                        return Err(format!("ID Token validation failed after decompression attempt (original decompression error was 'corrupt deflate stream'). JWT error: {}", err));
                                    } else {
                                        return Err(format!(
                                            "JWT decoding/validation error: {}",
                                            err
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Err("No matching key found in JWKS or ID token signature verification failed after trying all keys.".to_string())
    }
}
