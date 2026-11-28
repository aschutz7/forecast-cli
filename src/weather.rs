use crate::utils;
use reqwest::{Error, Result, get};
use serde::{Deserialize, Serialize};
use urlencoding::encode;

struct ForecastDefaults {
    timezone: &'static str,
    forecast_days: u8,
    wind_speed_unit: &'static str,
    temperature_unit: &'static str,
    precipitation_unit: &'static str,
    daily_opts: &'static [DailyOpts],
    hourly_opts: &'static [HourlyOpts],
}

struct GeocodingDefaults {
    count: u8,              // 10
    language: &'static str, // en
    format: &'static str,   // json
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum DailyOpts {
    #[serde(rename = "temperature_2m_max")]
    Temperature2mMax,
    #[serde(rename = "temperature_2m_min")]
    Temperature2mMin,
    #[serde(rename = "wind_speed_10m_max")]
    WindSpeed10mMax,

    WeatherCode,
    ApparentTemperatureMin,
    ApparentTemperatureMax,
    PrecipitationProbabilityMax,
}

impl DailyOpts {
    pub fn as_str(&self) -> String {
        serde_json::to_value(self)
            .unwrap()
            .as_str()
            .unwrap()
            .to_string()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum HourlyOpts {
    #[serde(rename = "temperature_2m")]
    Temperature2m,
    #[serde(rename = "wind_speed_10m")]
    WindSpeed10m,

    ApparentTemperature,
    PrecipitationProbability,
    Precipitation,
    WeatherCode,
}

impl HourlyOpts {
    pub fn as_str(&self) -> String {
        serde_json::to_value(self)
            .unwrap()
            .as_str()
            .unwrap()
            .to_string()
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GeocodingRequestData {
    pub name: String,     // zip code or search content
    pub count: u8,        // 10
    pub language: String, // en
    pub format: String,   // json
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GeocodingSearchResult {
    pub id: u64,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub elevation: Option<f64>,
    pub feature_code: Option<String>,
    pub country_code: Option<String>,
    pub admin1_id: Option<u64>,
    pub admin2_id: Option<u64>,
    pub timezone: Option<String>,
    pub population: Option<u32>,
    #[serde(default)] // empty array by default
    pub postcodes: Vec<String>,
    pub country_id: Option<u64>,
    pub country: Option<String>,
    pub admin1: Option<String>,
    pub admin2: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GeocodingResponse {
    #[serde(default)] // once again, empty array by default to prevent unhandled cases
    pub results: Vec<GeocodingSearchResult>,
    pub generationtime_ms: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ForecastRequestData {
    pub latitude: f64,
    pub longitude: f64,
    pub daily: Vec<DailyOpts>,
    pub hourly: Vec<HourlyOpts>,
    pub timezone: String,
    pub forecast_days: u8,
    pub wind_speed_unit: String,
    pub temperature_unit: String,
    pub precipitation_unit: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ForecastResponse {
    pub latitude: f64,
    pub longitude: f64,
    pub elevation: f64,
    pub generationtime_ms: f64,
    pub utc_offset_seconds: i32,
    pub timezone: String,
    pub timezone_abbreviation: String,
    pub hourly_units: HourlyUnits,
    pub hourly: HourlyForecast,
    pub daily_units: DailyUnits,
    pub daily: DailyForecast,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TomorrowForecast {
    pub date: String,
    pub high: f64,
    pub low: f64,
    pub feels_like_high: f64,
    pub feels_like_low: f64,
    pub wind_speed_max: f64,
    pub precipitation_probability: u8,
    pub weather_code: u8,
    pub periods: Vec<PeriodForecast>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct HourlyForecast {
    pub time: Vec<String>,
    pub temperature_2m: Vec<f64>,
    pub apparent_temperature: Vec<f64>,
    pub precipitation_probability: Vec<u8>,
    pub precipitation: Vec<f64>,
    pub weather_code: Vec<u8>,
    pub wind_speed_10m: Vec<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PeriodForecast {
    pub period: String,
    pub high: f64,
    pub low: f64,
    pub feels_like_high: f64,
    pub feels_like_low: f64,
    pub precipitation_probability: u8,
    pub weather_code: u8,
    pub wind_speed_max: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DailyForecast {
    pub time: Vec<String>,
    pub temperature_2m_max: Vec<f64>,
    pub temperature_2m_min: Vec<f64>,
    pub weather_code: Vec<u8>,
    pub apparent_temperature_min: Vec<f64>,
    pub apparent_temperature_max: Vec<f64>,
    pub wind_speed_10m_max: Vec<f64>,
    pub precipitation_probability_max: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct HourlyUnits {
    pub time: String,
    pub temperature_2m: String,
    pub apparent_temperature: String,
    pub precipitation_probability: String,
    pub precipitation: String,
    pub weather_code: String,
    pub wind_speed_10m: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DailyUnits {
    pub time: String,
    pub temperature_2m_max: String,
    pub temperature_2m_min: String,
    pub weather_code: String,
    pub apparent_temperature_min: String,
    pub apparent_temperature_max: String,
    pub wind_speed_10m_max: String,
    pub precipitation_probability_max: String,
}

const FORECAST_BASE_URL: &str = "https://api.open-meteo.com/v1/forecast";
const GEOCODING_BASE_URL: &str = "https://geocoding-api.open-meteo.com/v1/search";
const FORECAST_DEFAULTS: ForecastDefaults = ForecastDefaults {
    // use the location's timezone so tomorrow lines up with the city being searched
    timezone: "auto",
    forecast_days: 3,
    wind_speed_unit: "mph",
    temperature_unit: "fahrenheit",
    precipitation_unit: "inch",
    daily_opts: &[
        DailyOpts::Temperature2mMax,
        DailyOpts::Temperature2mMin,
        DailyOpts::WindSpeed10mMax,
        DailyOpts::WeatherCode,
        DailyOpts::ApparentTemperatureMin,
        DailyOpts::ApparentTemperatureMax,
        DailyOpts::PrecipitationProbabilityMax,
    ],
    hourly_opts: &[
        HourlyOpts::Temperature2m,
        HourlyOpts::WindSpeed10m,
        HourlyOpts::WeatherCode,
        HourlyOpts::ApparentTemperature,
        HourlyOpts::PrecipitationProbability,
        HourlyOpts::Precipitation,
    ],
};
const GEOCODING_DEFAULTS: GeocodingDefaults = GeocodingDefaults {
    count: 10,
    language: "en",
    format: "json",
};

fn construct_forecast_request(lat: f64, lon: f64) -> ForecastRequestData {
    ForecastRequestData {
        latitude: lat,
        longitude: lon,
        daily: FORECAST_DEFAULTS.daily_opts.to_vec(),
        hourly: FORECAST_DEFAULTS.hourly_opts.to_vec(),
        timezone: String::from(FORECAST_DEFAULTS.timezone),
        forecast_days: FORECAST_DEFAULTS.forecast_days,
        wind_speed_unit: String::from(FORECAST_DEFAULTS.wind_speed_unit),
        temperature_unit: String::from(FORECAST_DEFAULTS.temperature_unit),
        precipitation_unit: String::from(FORECAST_DEFAULTS.precipitation_unit),
    }
}

fn construct_geocoding_request(search: String) -> GeocodingRequestData {
    GeocodingRequestData {
        // spaces and things like & can mess up the query if the city name goes in as-is
        name: encode(&search).to_string(),
        count: GEOCODING_DEFAULTS.count,
        language: String::from(GEOCODING_DEFAULTS.language),
        format: String::from(GEOCODING_DEFAULTS.format),
    }
}

fn construct_forecast_url(data: &ForecastRequestData) -> String {
    // reuse the serde names so the query matches the api's spelling for fields like temperature_2m_max
    let daily = data.daily.iter().map(DailyOpts::as_str).collect::<Vec<_>>();
    let hourly = data
        .hourly
        .iter()
        .map(HourlyOpts::as_str)
        .collect::<Vec<_>>();

    let url: String = format!(
        "{}?latitude={}&longitude={}&daily={}&hourly={}&timezone={}&forecast_days={}&wind_speed_unit={}&temperature_unit={}&precipitation_unit={}",
        FORECAST_BASE_URL,
        data.latitude,
        data.longitude,
        daily.join(","),
        hourly.join(","),
        data.timezone,
        data.forecast_days,
        data.wind_speed_unit,
        data.temperature_unit,
        data.precipitation_unit
    );

    url
}

fn construct_geocoding_url(data: &GeocodingRequestData) -> String {
    let url: String = format!(
        "{}?name={}&count={}&language={}&format={}",
        GEOCODING_BASE_URL, data.name, data.count, data.language, data.format,
    );

    url
}

async fn send_forecast_get(data: &ForecastRequestData) -> Result<ForecastResponse> {
    let url: String = construct_forecast_url(data);

    let res = get(url)
        .await?
        .error_for_status()?
        .json::<ForecastResponse>()
        .await?;

    Ok(res)
}

async fn send_geocoding_get(data: &GeocodingRequestData) -> Result<GeocodingResponse> {
    let url: String = construct_geocoding_url(data);

    let res = get(url)
        .await?
        .error_for_status()?
        .json::<GeocodingResponse>()
        .await?;

    Ok(res)
}

fn extract_tomorrow_forecast(response: &ForecastResponse) -> anyhow::Result<TomorrowForecast> {
    // the api sends a separate list for each daily value, and index 0 is today at that location
    let daily = &response.daily;

    let date = daily
        .time
        .get(1)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Missing forecast date"))?;
    let high = daily
        .temperature_2m_max
        .get(1)
        .copied()
        .ok_or_else(|| anyhow::anyhow!("Missing high temperature"))?;
    let low = daily
        .temperature_2m_min
        .get(1)
        .copied()
        .ok_or_else(|| anyhow::anyhow!("Missing low temperature"))?;
    let feels_like_high = daily
        .apparent_temperature_max
        .get(1)
        .copied()
        .ok_or_else(|| anyhow::anyhow!("Missing feels like high temperature"))?;
    let feels_like_low = daily
        .apparent_temperature_min
        .get(1)
        .copied()
        .ok_or_else(|| anyhow::anyhow!("Missing feels like low temperature"))?;
    let wind_speed_max = daily
        .wind_speed_10m_max
        .get(1)
        .copied()
        .ok_or_else(|| anyhow::anyhow!("Missing max wind speed"))?;
    let precipitation_probability = daily
        .precipitation_probability_max
        .get(1)
        .copied()
        .ok_or_else(|| anyhow::anyhow!("Missing precipitation probability"))?;
    let weather_code = daily
        .weather_code
        .get(1)
        .copied()
        .ok_or_else(|| anyhow::anyhow!("Missing weather code"))?;

    let periods = extract_period_forecasts(response)?;

    Ok(TomorrowForecast {
        date,
        high,
        low,
        feels_like_high,
        feels_like_low,
        wind_speed_max,
        precipitation_probability,
        weather_code,
        periods,
    })
}

fn build_period_forecast(
    period: &str,
    hourly: &HourlyForecast,
    indices: &[usize],
) -> anyhow::Result<PeriodForecast> {
    assert!(matches!(period, "morning" | "afternoon" | "evening"));

    if indices.is_empty() {
        return Err(anyhow::anyhow!("Missing forecast indices for {}", period));
    }

    let mut temperatures: Vec<f64> = Vec::new();
    let mut apparent_temperatures: Vec<f64> = Vec::new();
    let mut wind_speeds: Vec<f64> = Vec::new();
    let mut precipitation_probabilities: Vec<u8> = Vec::new();
    let mut weather_codes: Vec<u8> = Vec::new();

    for index in indices {
        temperatures.push(
            hourly
                .temperature_2m
                .get(*index)
                .copied()
                .ok_or_else(|| anyhow::anyhow!("Missing temperature"))?,
        );

        apparent_temperatures.push(
            hourly
                .apparent_temperature
                .get(*index)
                .copied()
                .ok_or_else(|| anyhow::anyhow!("Missing apparent temperature"))?,
        );

        wind_speeds.push(
            hourly
                .wind_speed_10m
                .get(*index)
                .copied()
                .ok_or_else(|| anyhow::anyhow!("Missing wind speed"))?,
        );

        precipitation_probabilities.push(
            hourly
                .precipitation_probability
                .get(*index)
                .copied()
                .ok_or_else(|| anyhow::anyhow!("Missing precipitation probability"))?,
        );

        weather_codes.push(
            hourly
                .weather_code
                .get(*index)
                .copied()
                .ok_or_else(|| anyhow::anyhow!("Missing weather code"))?,
        );
    }

    let high = temperatures
        .iter()
        .copied()
        .reduce(f64::max)
        .ok_or_else(|| anyhow::anyhow!("Missing high temperature"))?;

    let low = temperatures
        .iter()
        .copied()
        .reduce(f64::min)
        .ok_or_else(|| anyhow::anyhow!("Missing low temperature"))?;

    let feels_like_high = apparent_temperatures
        .iter()
        .copied()
        .reduce(f64::max)
        .ok_or_else(|| anyhow::anyhow!("Missing feels like high temperature"))?;

    let feels_like_low = apparent_temperatures
        .iter()
        .copied()
        .reduce(f64::min)
        .ok_or_else(|| anyhow::anyhow!("Missing feels like low temperature"))?;

    let wind_speed_max = wind_speeds
        .iter()
        .copied()
        .reduce(f64::max)
        .ok_or_else(|| anyhow::anyhow!("Missing max wind speed"))?;

    let precipitation_probability = precipitation_probabilities
        .iter()
        .copied()
        .max()
        .ok_or_else(|| anyhow::anyhow!("Missing precipitation probability"))?;

    let mut weather_code: u8 = 0;
    let mut max_count: usize = 0;

    // find the most frequently occurring weather code
    for code in &weather_codes {
        let mut count: usize = 0;

        for other_code in &weather_codes {
            if code == other_code {
                count += 1;
            }
        }

        if count > max_count {
            max_count = count;
            weather_code = *code;
        }
    }

    Ok(PeriodForecast {
        period: period.to_string(),
        high,
        low,
        feels_like_high,
        feels_like_low,
        precipitation_probability,
        weather_code,
        wind_speed_max,
    })
}

fn extract_period_forecasts(response: &ForecastResponse) -> anyhow::Result<Vec<PeriodForecast>> {
    let daily = &response.daily;

    let tmr_date = daily
        .time
        .get(1)
        .ok_or_else(|| anyhow::anyhow!("Missing forecast date"))?;

    // all time range max's are inclusive
    let mut morning_indices: Vec<usize> = Vec::new(); // 5 - 11
    let mut afternoon_indices: Vec<usize> = Vec::new(); // 12 - 17
    let mut evening_indices: Vec<usize> = Vec::new(); // 18 - 23

    for (index, timestamp) in response.hourly.time.iter().enumerate() {
        if timestamp.starts_with(tmr_date) {
            // current element is a timestamp in tomorrow
            let hour = timestamp
                .split('T')
                .nth(1)
                .unwrap()
                .split(':')
                .nth(0)
                .unwrap()
                .trim()
                .parse::<u8>();

            match hour {
                Ok(5..=11) => morning_indices.push(index),
                Ok(12..=17) => afternoon_indices.push(index),
                Ok(18..=23) => evening_indices.push(index),
                _ => {} // outside of necessary time range, ignore
            }
        }
    }

    let hourly = &response.hourly;

    let morning = build_period_forecast("morning", hourly, &morning_indices)?;
    let afternoon = build_period_forecast("afternoon", hourly, &afternoon_indices)?;
    let evening = build_period_forecast("evening", hourly, &evening_indices)?;

    Ok(vec![morning, afternoon, evening])
}

pub async fn cascade_fetch_weather(search: &str) -> anyhow::Result<TomorrowForecast> {
    // anyhow provides default results
    utils::display(0, "Fetching location...".to_string());
    let location_res = send_geocoding_get(&construct_geocoding_request(search.to_string())).await?; // from testing, sometimes two results may oddly be output for same area with differing lat/lon, in that case, just use first that matches name exactly (ignore caps)
    let results: Vec<GeocodingSearchResult> = location_res.results;
    // a zip search can come back with a city name, so keep the api's first hit if the text doesn't match
    let Some(usable_result) = results
        .iter()
        .find(|r| r.name.eq_ignore_ascii_case(&search))
        .or_else(|| results.first())
    else {
        return Err(anyhow::anyhow!(format!(
            "No location results found for \"{}\"",
            search
        )));
    }; // if there is NOT a result, fall back to first

    let lat: f64 = usable_result.latitude;
    let lon = usable_result.longitude;
    utils::display(0, "Fetching weather data...".to_string());

    let weather_res = send_forecast_get(&construct_forecast_request(lat, lon)).await?;

    fn unavailable_weather<T>() -> anyhow::Result<T> {
        Err(anyhow::anyhow!(
            "Tomorrow's weather forecast is unavailable"
        ))
    }

    // give one unavailable message if tomorrow is missing any of the fields we need
    if weather_res.daily.time.get(1).is_none()
        || weather_res.daily.weather_code.get(1).is_none()
        || weather_res.daily.apparent_temperature_max.get(1).is_none()
        || weather_res.daily.apparent_temperature_min.get(1).is_none()
        || weather_res
            .daily
            .precipitation_probability_max
            .get(1)
            .is_none()
        || weather_res.daily.temperature_2m_max.get(1).is_none()
        || weather_res.daily.temperature_2m_min.get(1).is_none()
        || weather_res.daily.wind_speed_10m_max.get(1).is_none()
    {
        return unavailable_weather();
    }

    extract_tomorrow_forecast(&weather_res)
}
