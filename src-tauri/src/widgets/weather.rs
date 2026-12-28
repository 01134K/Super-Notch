//! The Weather widgets' forecasts, from Open-Meteo (free, no account or
//! key), one per city the widgets show. Fetched only while a page has the
//! widget, every 15 minutes or when a city or the unit changes. Sends the city's name and its coordinates to
//! Open-Meteo, nothing else.

use std::{
    collections::HashMap,
    process::Command,
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use serde_json::Value;
use super_notch_core::Widget;
use tauri::{AppHandle, Emitter};

use crate::{config_store, notch::NOTCH_WINDOW};

const REFRESH: Duration = Duration::from_secs(15 * 60);
/// After a failed fetch, try again sooner.
const RETRY: Duration = Duration::from_secs(60);
const CHECK: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Forecast {
    city: String,
    fahrenheit: bool,
    temp: f64,
    feels_like: f64,
    /// WMO weather code (0 clear … 99 thunderstorm with hail).
    code: u32,
    is_day: bool,
    /// The next hours, from now.
    hourly: Vec<Hour>,
    /// Today and the next days.
    daily: Vec<Day>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct Hour {
    /// Local hour, 0–23.
    hour: u32,
    temp: f64,
    code: u32,
    is_day: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct Day {
    /// Local date, "2026-12-28".
    date: String,
    min: f64,
    max: f64,
    code: u32,
    /// Chance of rain, in percent.
    rain: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum WeatherState {
    Ready { forecast: Forecast },
    /// No place by that name.
    NotFound { city: String },
    Offline,
}

/// Forecasts by the city a widget asks for, as it asks ("" for the time
/// zone's city).
static STATE: Mutex<Option<HashMap<String, WeatherState>>> = Mutex::new(None);

pub fn state() -> HashMap<String, WeatherState> {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

/// A place a Weather widget asks for. Its key names it in the payload; the
/// page works out the same key (see `weatherKey` in the notch page).
#[derive(Debug, Clone, PartialEq)]
struct Wanted {
    key: String,
    name: String,
    at: Option<(f64, f64)>,
}

/// The places the Weather widgets ask for: a place picked in Settings (by
/// its coordinates), else an older city name, else "" for the time zone's.
fn wanted(config: &super_notch_core::Config) -> Vec<Wanted> {
    let mut places: Vec<Wanted> = Vec::new();
    for page in &config.pages {
        for (k, w) in page.widgets.iter().enumerate() {
            if *w != Widget::Weather {
                continue;
            }
            let own = page.settings.get(k).cloned().unwrap_or_default();
            let place = match (own.latitude, own.longitude) {
                (Some(lat), Some(lon)) => Wanted { key: format!("{lat:.3},{lon:.3}"), name: own.city, at: Some((lat, lon)) },
                _ => {
                    let name = if own.city.is_empty() { config.weather_city.clone() } else { own.city };
                    Wanted { key: name.clone(), name, at: None }
                }
            };
            if !places.iter().any(|p| p.key == place.key) {
                places.push(place);
            }
        }
    }
    places
}

#[derive(Debug, Clone, Serialize)]
pub struct Place {
    name: String,
    /// State or province, and country, to tell places of the same name apart.
    region: String,
    latitude: f64,
    longitude: f64,
}

/// Places whose name starts with `query`, for picking one in Settings.
pub fn search(query: &str, language: &str) -> Result<Vec<Place>, String> {
    let query = query.trim();
    if query.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?count=6&language={language}&name={}", encode(query));
    let data = get(&url).ok_or("offline")?;
    Ok(data["results"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|r| {
                    let region = [r["admin1"].as_str(), r["country"].as_str()].into_iter().flatten().collect::<Vec<_>>().join(", ");
                    Some(Place { name: r["name"].as_str()?.to_string(), region, latitude: r["latitude"].as_f64()?, longitude: r["longitude"].as_f64()? })
                })
                .collect()
        })
        .unwrap_or_default())
}

pub fn start(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        // When to fetch each city again, and in which unit it was fetched.
        let mut next: HashMap<String, (Instant, bool)> = HashMap::new();
        loop {
            let config = config_store::current();
            let places = wanted(&config);
            let keys: Vec<&String> = places.iter().map(|p| &p.key).collect();
            let mut changed = false;
            next.retain(|c, _| keys.contains(&c));
            {
                let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
                let before = state.as_ref().map_or(0, |s| s.len());
                state.get_or_insert_with(HashMap::new).retain(|c, _| keys.contains(&c));
                changed |= state.as_ref().map_or(0, |s| s.len()) != before;
            }
            for place in &places {
                let due = next.get(&place.key).is_none_or(|&(at, unit)| unit != config.fahrenheit || Instant::now() >= at);
                if !due {
                    continue;
                }
                let result = match place.at {
                    Some((lat, lon)) => forecast(lat, lon, &place.name, config.fahrenheit),
                    None => fetch(&city(&place.name), config.fahrenheit),
                };
                let wait = if matches!(result, WeatherState::Ready { .. }) { REFRESH } else { RETRY };
                next.insert(place.key.clone(), (Instant::now() + wait, config.fahrenheit));
                STATE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(place.key.clone(), result);
                changed = true;
            }
            if changed {
                let _ = app.emit_to(NOTCH_WINDOW, "weather", state());
            }
            thread::sleep(CHECK);
        }
    });
}

/// The chosen city, or else the city of the Mac's time zone (e.g.
/// "Asia/Bangkok" gives "Bangkok"), so it works without asking for location.
fn city(chosen: &str) -> String {
    if !chosen.is_empty() {
        return chosen.to_string();
    }
    std::fs::read_link("/etc/localtime")
        .ok()
        .and_then(|p| p.to_string_lossy().rsplit('/').next().map(|c| c.replace('_', " ")))
        .unwrap_or_else(|| "London".into())
}

fn get(url: &str) -> Option<Value> {
    let out = Command::new("/usr/bin/curl").args(["-sfL", "--max-time", "8", url]).output().ok()?;
    out.status.success().then(|| serde_json::from_slice(&out.stdout).ok()).flatten()
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn fetch(city: &str, fahrenheit: bool) -> WeatherState {
    let Some(places) = get(&format!("https://geocoding-api.open-meteo.com/v1/search?count=1&name={}", encode(city))) else {
        return WeatherState::Offline;
    };
    let Some(place) = places["results"].get(0) else {
        return WeatherState::NotFound { city: city.to_string() };
    };
    let (Some(lat), Some(lon)) = (place["latitude"].as_f64(), place["longitude"].as_f64()) else {
        return WeatherState::NotFound { city: city.to_string() };
    };
    forecast(lat, lon, place["name"].as_str().unwrap_or(city), fahrenheit)
}

fn forecast(lat: f64, lon: f64, name: &str, fahrenheit: bool) -> WeatherState {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&timezone=auto&forecast_days=6\
         &current=temperature_2m,apparent_temperature,weather_code,is_day\
         &hourly=temperature_2m,weather_code,is_day\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max{}",
        if fahrenheit { "&temperature_unit=fahrenheit" } else { "" }
    );
    let Some(data) = get(&url) else { return WeatherState::Offline };
    parse(&data, name, fahrenheit).map_or(WeatherState::Offline, |forecast| WeatherState::Ready { forecast })
}

fn parse(data: &Value, city: &str, fahrenheit: bool) -> Option<Forecast> {
    let current = &data["current"];
    let num = |v: &Value| v.as_f64().unwrap_or(0.0);
    let code = |v: &Value| v.as_u64().unwrap_or(0) as u32;
    // Hourly times are local ("2026-12-28T14:00"); start at the current hour.
    let now = current["time"].as_str()?.get(..13)?;
    let h = &data["hourly"];
    let times = h["time"].as_array()?;
    let start = times.iter().position(|t| t.as_str().and_then(|t| t.get(..13)) == Some(now)).unwrap_or(0);
    let hourly = (start..(start + 12).min(times.len()))
        .map(|i| Hour {
            hour: times[i].as_str().and_then(|t| t.get(11..13)).and_then(|t| t.parse().ok()).unwrap_or(0),
            temp: num(&h["temperature_2m"][i]),
            code: code(&h["weather_code"][i]),
            is_day: h["is_day"][i].as_u64() == Some(1),
        })
        .collect();
    let d = &data["daily"];
    let daily = d["time"]
        .as_array()?
        .iter()
        .enumerate()
        .map(|(i, t)| Day {
            date: t.as_str().unwrap_or_default().to_string(),
            min: num(&d["temperature_2m_min"][i]),
            max: num(&d["temperature_2m_max"][i]),
            code: code(&d["weather_code"][i]),
            rain: d["precipitation_probability_max"][i].as_u64().unwrap_or(0) as u32,
        })
        .collect();
    Some(Forecast {
        city: city.to_string(),
        fahrenheit,
        temp: num(&current["temperature_2m"]),
        feels_like: num(&current["apparent_temperature"]),
        code: code(&current["weather_code"]),
        is_day: current["is_day"].as_u64() == Some(1),
        hourly,
        daily,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_forecast() {
        let data: Value = serde_json::from_str(
            r#"{
            "current": {"time": "2026-12-28T14:15", "temperature_2m": 31.2, "apparent_temperature": 35.0, "weather_code": 2, "is_day": 1},
            "hourly": {"time": ["2026-12-28T13:00", "2026-12-28T14:00", "2026-12-28T15:00"],
                       "temperature_2m": [30, 31, 32], "weather_code": [1, 2, 61], "is_day": [1, 1, 1]},
            "daily": {"time": ["2026-12-28", "2026-12-29"], "weather_code": [2, 61],
                      "temperature_2m_max": [33, 32], "temperature_2m_min": [25, 24], "precipitation_probability_max": [10, 80]}
        }"#,
        )
        .unwrap();
        let f = parse(&data, "Bangkok", false).unwrap();
        assert_eq!(f.temp, 31.2);
        // From the current hour on.
        assert_eq!(f.hourly.iter().map(|h| h.hour).collect::<Vec<_>>(), vec![14, 15]);
        assert_eq!(f.daily[1].rain, 80);
        assert_eq!(f.daily[1].code, 61);
    }

    #[test]
    fn city_from_time_zone_or_choice() {
        assert_eq!(city("Chiang Mai"), "Chiang Mai");
        assert!(!city("").is_empty());
        assert_eq!(encode("São Paulo"), "S%C3%A3o%20Paulo");
    }
}
