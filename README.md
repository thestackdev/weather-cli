# Weather CLI

A simple command-line weather application built in Rust that fetches current weather data from OpenWeatherMap API.

## Features

- Fetch current weather for any city worldwide
- Clean, formatted terminal output
- Proper error handling with helpful messages
- Environment-based API key configuration

## Prerequisites

- [Rust](https://rustup.rs/) (1.75 or later)
- [OpenWeatherMap API key](https://openweathermap.org/api) (free tier available)

## Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/weather-cli.git
cd weather-cli

# Build the project
cargo build --release

# The binary will be at ./target/release/weather-cli
```

## Configuration

Create a `.env` file in the project root:

```env
OPENWEATHERMAP_API_KEY=your_api_key_here
```

To get an API key:
1. Sign up at [OpenWeatherMap](https://openweathermap.org/)
2. Go to [API Keys](https://home.openweathermap.org/api_keys)
3. Generate a new key (free tier is sufficient)

## Usage

```bash
# Basic usage
cargo run -- --city London

# Or if installed
weather-cli --city "New York"

# Show help
weather-cli --help
```

### Example Output

```
Fetching weather for London...

  Weather in London, GB
  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  Condition:    scattered clouds
  Temperature:  5.6°C (feels like 1.4°C)
  Min/Max:      5.0°C / 6.7°C
  Humidity:     81%
  Wind:         6.7 m/s W
  Pressure:     1008 hPa
  Visibility:   10 km
```

### Error Handling

The CLI provides helpful error messages:

```bash
$ weather-cli --city "invalidcity123"
Error: City 'invalidcity123' not found. Please check the spelling and try again

$ weather-cli --city London  # without .env file
Error: Missing API key: Please set OPENWEATHERMAP_API_KEY in your .env file
```

## Project Structure

```
weather-cli/
├── Cargo.toml           # Dependencies and project metadata
├── .env                 # API key (not committed to git)
└── src/
    ├── main.rs          # CLI arguments and main logic
    ├── lib.rs           # Module exports
    ├── models.rs        # API response types and Display impl
    └── error.rs         # Custom error types using thiserror
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| `tokio` | Async runtime for non-blocking I/O |
| `clap` | Command-line argument parsing |
| `reqwest` | HTTP client for API requests |
| `serde` | JSON deserialization |
| `thiserror` | Custom error type definitions |
| `dotenvy` | Load environment variables from `.env` |

## License

MIT
