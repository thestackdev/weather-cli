use clap::Parser;
use std::env;
use std::process;
use weather_cli::error::WeatherError;
use weather_cli::models::WeatherResponse;

#[derive(Parser, Debug)]
#[command(name = "weather-cli")]
#[command(version, about = "Get current weather for any city", long_about = None)]
struct Args {
    /// City name to get weather for
    #[arg(short, long)]
    city: String,

    /// Use metric units (Celsius) - default
    #[arg(long, default_value = "true")]
    metric: bool,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    if let Err(e) = run().await {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

async fn run() -> Result<(), WeatherError> {
    let args = Args::parse();
    let api_key = env::var("OPENWEATHERMAP_API_KEY")?;

    println!("Fetching weather for {}...", args.city);

    let weather = fetch_weather(&args.city, &api_key).await?;

    println!("{}", weather);

    Ok(())
}

async fn fetch_weather(city: &str, api_key: &str) -> Result<WeatherResponse, WeatherError> {
    let url = format!(
        "https://api.openweathermap.org/data/2.5/weather?q={}&appid={}&units=metric",
        city, api_key
    );

    let response = reqwest::get(&url).await?;

    match response.status().as_u16() {
        200 => {
            let weather: WeatherResponse = response.json().await?;
            Ok(weather)
        }
        401 => Err(WeatherError::InvalidApiKey),
        404 => Err(WeatherError::CityNotFound(city.to_string())),
        code => Err(WeatherError::ApiError(format!("HTTP status {}", code))),
    }
}
