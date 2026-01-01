use std::env::VarError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum WeatherError {
    #[error("Missing API key: Please set OPENWEATHERMAP_API_KEY in your .env file")]
    MissingApiKey(#[from] VarError),

    #[error("Network error: Failed to connect to weather service")]
    NetworkError(#[from] reqwest::Error),

    #[error("City '{0}' not found. Please check the spelling and try again")]
    CityNotFound(String),

    #[error("Invalid API key. Please check your OPENWEATHERMAP_API_KEY")]
    InvalidApiKey,

    #[error("Weather service error: {0}")]
    ApiError(String),
}
