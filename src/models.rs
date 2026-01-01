use serde::Deserialize;
use std::fmt;

#[derive(Debug, Deserialize)]
pub struct WeatherResponse {
    pub coord: Coord,
    pub weather: Vec<Weather>,
    pub main: Main,
    pub visibility: i64,
    pub wind: Wind,
    pub clouds: Clouds,
    pub dt: i64,
    pub sys: Sys,
    pub timezone: i64,
    pub id: i64,
    pub name: String,
    pub cod: i64,
}

#[derive(Debug, Deserialize)]
pub struct Coord {
    pub lon: f64,
    pub lat: f64,
}

#[derive(Debug, Deserialize)]
pub struct Weather {
    pub id: i64,
    pub main: String,
    pub description: String,
    pub icon: String,
}

#[derive(Debug, Deserialize)]
pub struct Main {
    pub temp: f64,
    pub feels_like: f64,
    pub temp_min: f64,
    pub temp_max: f64,
    pub pressure: i64,
    pub humidity: i64,
    pub sea_level: Option<i64>,
    pub grnd_level: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct Wind {
    pub speed: f64,
    pub deg: i64,
    pub gust: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct Clouds {
    pub all: i64,
}

#[derive(Debug, Deserialize)]
pub struct Sys {
    pub country: String,
    pub sunrise: i64,
    pub sunset: i64,
}

impl fmt::Display for WeatherResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = self
            .weather
            .first()
            .map(|w| w.description.as_str())
            .unwrap_or("Unknown");

        let wind_dir = degree_to_direction(self.wind.deg);

        write!(
            f,
            r#"
  Weather in {}, {}
  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  Condition:    {}
  Temperature:  {:.1}°C (feels like {:.1}°C)
  Min/Max:      {:.1}°C / {:.1}°C
  Humidity:     {}%
  Wind:         {:.1} m/s {}
  Pressure:     {} hPa
  Visibility:   {} km
"#,
            self.name,
            self.sys.country,
            description,
            self.main.temp,
            self.main.feels_like,
            self.main.temp_min,
            self.main.temp_max,
            self.main.humidity,
            self.wind.speed,
            wind_dir,
            self.main.pressure,
            self.visibility / 1000
        )
    }
}

fn degree_to_direction(deg: i64) -> &'static str {
    match deg {
        0..=22 => "N",
        23..=67 => "NE",
        68..=112 => "E",
        113..=157 => "SE",
        158..=202 => "S",
        203..=247 => "SW",
        248..=292 => "W",
        293..=337 => "NW",
        338..=360 => "N",
        _ => "",
    }
}
