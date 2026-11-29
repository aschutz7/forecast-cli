# forecast-cli

A simple weather forecasting and clothes recommending CLI tool

## Project Goal

I often will check the weather for the next day and take into account the feels like, actual temperature and the weather (wind, precipitation, etc). This grows tedious and could totally be somewhat automated.

## MVP Scope

- Retrieve next day’s weather forecast
- Analyze weather (feels-like, actual, etc)
- Output/display user recommendations

## How It Works

The application takes a city name or zip code through the command line and uses the Open-Meteo Geocoding API to get its coordinates. It then uses the Open-Meteo Weather API to retrieve the next day's forecast, including temperature, feels-like temperature, wind, precipitation, and weather conditions.

The weather data is used to determine what clothing to recommend based on different conditions. It also provides separate recommendations for the morning, afternoon, and evening using hourly weather data.

![System Diagram](docs/system-diagram.png)

## Tech Stack

**Language:** Rust

**Libraries:**

- **reqwest:** for making HTTP requests
- **serde/serde_json:** for parsing JSON responses into usable Rust objects
- **clap:** for handling command line arguments
- **tokio:** for handling async requests
- **anyhow:** for error handling
- **colored:** for colored terminal output
- **comfy-table:** for displaying forecast and recommendation tables
- **urlencoding:** for encoding location searches

**Data Storage:**
No persistent data storage is really needed, if it is needed in future, a simple JSON file will suffice.

**External Data Source:**

- Open-Meteo Weather API: for free weather data retrieval, accessed through the earlier mentioned reqwest package
- Open-Meteo Geocoding API: for retrieving coordinates from a city name or zip code

## Setup and Usage

1. Install Rust and Cargo if not already installed: https://rustup.rs/
2. Clone the Github repo:

   `git clone https://github.com/aschutz7/forecast-cli.git`

3. Navigate to the project folder:

   `cd forecast-cli`

4. Build the application:

   `cargo build`

5. Run the application with a city name or zip code:

   `cargo run -- 47906`

   Or:

   `cargo run -- West Lafayette`

An internet connection is required to retrieve weather data.

### Example Input

`cargo run -- 47906`

### Example Output

```text
[INFO] Fetching location...
[INFO] Fetching weather data...

TOMORROW'S FORECAST
Date:           2026-11-29
Temperature:    44°F / 38°F
Feels like:     39°F / 30°F
Wind:           18.9 mph
Precipitation:  100%
Conditions:     Rain

CLOTHING RECOMMENDATIONS
Top:          Sweatshirt
Outerwear:    Insulated jacket
Bottom:       Long pants / sweatpants
Footwear:     Water-resistant shoes
Accessories:  Gloves, Umbrella

NOTES
- Precipitation likely
- Freezing possible

TIME-OF-DAY RECOMMENDATIONS

Morning
Feels like:  38°F / 33°F
Top:         Sweatshirt
Outerwear:   Medium-weight jacket

Afternoon
Feels like:  39°F / 37°F
Top:         Sweatshirt
Outerwear:   Medium-weight jacket

Evening
Feels like:  36°F / 30°F
Top:         Sweatshirt
Outerwear:   Insulated jacket
```

## Roadmap
### MVP
- [x] Initialize a Rust project and set up the Github repo
- [x] Test the Open-Meteo API and understand its response structure
- [x] Retrieve weather data through Rust
- [x] Parse JSON data and extract tomorrow's forecast
- [x] Implement clothing recommendations based on weather conditions
- [x] Set up CLI arguments and display weather information
- [x] Test different weather conditions and implement error handling

### V2.0+
- [x] Recommend outfits based on time of day, rather than day as a whole
- [ ] Allow users to customize clothing preferences (what to wear in precipitation vs mostly cloudy, etc)
- [ ] Save/track previous recommendations and feedback on them for future use

## Chunked Build Plan
1. Initialize a Rust project using cargo, set up the Github repo, and install required dependencies through cargo.
2. Run some sample tests of the Open-Meteo API to understand data response, structure, etc.
3. Set up a prototype of retrieval through Rust to fetch weather data from API.
4. Parse retrieved JSON data to extract needed info like temp, precipitation, etc.
5. Set up CLI interface to accept user commands, arguments, and display weather info.
6. Test applications with different weather conditions, bad args, etc and implement error handling.
7. Finalize (clean up workspace (remove temp testing files), write README.md, ensure all work is committed and builds).

## Documentation
- [Eisenhower Matrix](docs/eisenhower-matrix.pdf)
- [System Diagram](docs/system-diagram.png)

## Demo
![Video walkthrough](https://youtu.be/leij16dWNRk)