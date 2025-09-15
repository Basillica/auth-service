use actix_web::{
    Error,
    cookie::Cookie,
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    error::ErrorUnauthorized,
};
use actix_web::{HttpMessage, http};
use futures_util::future::LocalBoxFuture;
use std::future::{Ready, ready};
use std::{borrow::Cow, rc::Rc};

use crate::models::User;
use crate::utils::jwt::jwt;

#[derive(Debug, Clone)]
struct TokenUser {
    #[allow(dead_code)]
    token: Cow<'static, str>,
}

#[allow(dead_code)]
pub struct TokenAuth(Rc<TokenUser>);

impl Default for TokenAuth {
    fn default() -> TokenAuth {
        TokenAuth(Rc::new(TokenUser {
            token: Cow::Borrowed(""),
        }))
    }
}

impl<S, B> Transform<S, ServiceRequest> for TokenAuth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = TokenAuthMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(TokenAuthMiddleware { service }))
    }
}

pub struct TokenAuthMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for TokenAuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    // forward_ready!(service);

    fn poll_ready(
        &self,
        ctx: &mut core::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        if req.method() == http::Method::OPTIONS {
            let fut = self.service.call(req);
            return Box::pin(async move {
                let res = fut.await?;
                Ok(res)
            });
        }

        let path = req.path();
        if path.contains("/public/") {
            let fut = self.service.call(req);
            return Box::pin(async move {
                let res = fut.await?;
                Ok(res)
            });
        };

        let auth_header = req.headers().get("Authorization");
        let cookie = req
            .cookie("token")
            .unwrap_or_else(|| Cookie::new("token", ""));
        if let Some(auth_header) = auth_header {
            match auth_header.to_str() {
                Ok(token) => {
                    let parts: Vec<&str> = token.split(" ").collect();
                    if parts.len() == 2 && parts[0] == "Bearer" {
                        if !jwt::decode(parts[1]) {
                            return Box::pin(async move {
                                Err(ErrorUnauthorized(
                                    "authorization header is invalid".to_string(),
                                ))
                            });
                        }
                    }
                }
                Err(e) => return Box::pin(async move { Err(ErrorUnauthorized(e.to_string())) }),
            }
        } else {
            if cookie.value() != "" {
                if !jwt::decode(cookie.value()) {
                    return Box::pin(async move {
                        Err(ErrorUnauthorized(
                            "authorization header is invalid".to_string(),
                        ))
                    });
                }
            } else {
                return Box::pin(async move {
                    Err(ErrorUnauthorized(
                        "authorization header was not present in request".to_string(),
                    ))
                });
            }
        }

        let user_data = req.headers().get("User-Data");
        if let Some(value) = user_data {
            match value.to_str() {
                Ok(user_string) => {
                    let user = serde_json::from_str::<User>(user_string);
                    if user.is_err() {
                        return Box::pin(async move {
                            Err(ErrorUnauthorized(
                                "could not validate user_data value in header",
                            ))
                        });
                    }
                    req.extensions_mut().insert(user.unwrap());
                }
                Err(e) => return Box::pin(async move { Err(ErrorUnauthorized(e.to_string())) }),
            }
        } else {
            return Box::pin(async move {
                Err(ErrorUnauthorized("user_data header is missing in request"))
            });
        }

        let fut = self.service.call(req);
        Box::pin(async move {
            let res = fut.await?;
            Ok(res)
        })
    }
}
