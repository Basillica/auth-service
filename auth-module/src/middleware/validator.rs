use actix_web::web::BytesMut;
use actix_web::{
    Error, HttpMessage,
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    error::ErrorUnauthorized,
};
use futures_util::StreamExt;
use futures_util::future::{LocalBoxFuture, Ready, ok};
use serde::Deserialize;
use std::marker::PhantomData;
use validator::Validate;

use crate::models::User;

// #[allow(dead_code)]
pub struct PayloadValidator {
    _phantom: PhantomData<Box<dyn Validate + Send + Sync>>,
}

impl PayloadValidator {
    #[allow(dead_code)]
    pub fn new() -> Self {
        PayloadValidator {
            _phantom: PhantomData,
        }
    }

    #[allow(dead_code)]
    pub fn validate<T>(&self, data: T) -> Result<(), validator::ValidationErrors>
    where
        T: Validate + Deserialize<'static> + Send + Sync + 'static,
    {
        let boxed_data: Box<dyn Validate + Send + Sync> = Box::new(data);
        boxed_data.validate()
    }
}

impl<S, B> Transform<S, ServiceRequest> for PayloadValidator
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = PayloadValidatorMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(PayloadValidatorMiddleware { service })
    }
}

pub struct PayloadValidatorMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for PayloadValidatorMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(
        &self,
        ctx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, mut req: ServiceRequest) -> Self::Future {
        let method = req.method().clone();

        if method == actix_web::http::Method::POST || method == actix_web::http::Method::PUT {
            let mut body = BytesMut::new();
            return Box::pin(async move {
                while let Some(chunk) = req.take_payload().next().await {
                    body.extend_from_slice(&chunk.unwrap());
                }
                let body_str = std::str::from_utf8(&body).unwrap_or_default();
                match serde_json::from_str::<User>(body_str) {
                    Ok(v) => {
                        if let Err(e) = v.validate() {
                            let errors = e.field_errors();
                            let error_messages: Vec<String> = errors
                                .iter()
                                .flat_map(|(_, field_errors)| {
                                    field_errors.iter().filter_map(|e| {
                                        e.message.clone().map(|msg| msg.to_string())
                                    })
                                })
                                .collect();
                            return Err(ErrorUnauthorized(format!("{:?}:?", error_messages)));
                        }
                    }
                    Err(e) => return Err(ErrorUnauthorized(e.to_string())),
                }
                return Err(ErrorUnauthorized("invalid message provided".to_string()));
            });
        }

        let fut = self.service.call(req);
        Box::pin(async move {
            let res = fut.await?;
            Ok(res)
        })
    }
}

pub fn validate_payload<T>(data: &T) -> Option<String>
where
    T: Validate,
{
    let result = data.validate();
    match result {
        Ok(_) => {
            println!("valid payload");
            None
        }
        Err(e) => {
            let errors = e.field_errors();
            let error_messages: Vec<String> = errors
                .iter()
                .flat_map(|(_, field_errors)| {
                    field_errors
                        .iter()
                        .filter_map(|e| e.message.clone().map(|msg| msg.to_string()))
                })
                .collect();
            tracing::error!("bad payload: {:?}", error_messages);
            Some(format!("{:?}", error_messages))
        }
    }
}
