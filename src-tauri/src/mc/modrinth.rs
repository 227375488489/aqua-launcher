use anyhow::{anyhow, Result};
use serde::de::DeserializeOwned;
use std::sync::atomic::{AtomicBool, Ordering};

const MIRROR: &str = "https://modrinth.black/v2";
const OFFICIAL: &str = "https://api.modrinth.com/v2";
const UA: &str = concat!("AquaLauncher/", env!("CARGO_PKG_VERSION"));

/// Once the official API answers, keep it first for the rest of the session.
/// The mirror stays as the fallback for networks where the official API is blocked.
static OFFICIAL_OK: AtomicBool = AtomicBool::new(false);

pub fn urls(path: &str) -> [String; 2] {
    let path = path.trim_start_matches('/');
    [format!("{MIRROR}/{path}"), format!("{OFFICIAL}/{path}")]
}

fn ordered(path: &str) -> [String; 2] {
    let [mirror, official] = urls(path);
    if OFFICIAL_OK.load(Ordering::Relaxed) {
        [official, mirror]
    } else {
        [mirror, official]
    }
}

pub async fn get_json<T: DeserializeOwned>(
    client: &reqwest::Client,
    path: &str,
    query: &[(&str, String)],
) -> Result<T> {
    let mut last = None;
    for url in ordered(path) {
        let official = url.starts_with(OFFICIAL);
        let result = client
            .get(url)
            .header("User-Agent", UA)
            .query(query)
            .send()
            .await
            .and_then(|response| response.error_for_status());
        match result {
            Ok(response) => match response.json::<T>().await {
                Ok(value) => {
                    if official {
                        OFFICIAL_OK.store(true, Ordering::Relaxed);
                    }
                    return Ok(value);
                }
                Err(error) => last = Some(anyhow!("Modrinth: ответ не разобран ({error})")),
            },
            Err(error) => last = Some(anyhow!("Modrinth недоступен: {error}")),
        }
    }
    Err(last.unwrap_or_else(|| anyhow!("Modrinth недоступен")))
}

pub async fn post_json<T: DeserializeOwned>(
    client: &reqwest::Client,
    path: &str,
    body: &serde_json::Value,
) -> Result<T> {
    let mut last = None;
    for url in ordered(path) {
        let official = url.starts_with(OFFICIAL);
        let result = client
            .post(url)
            .header("User-Agent", UA)
            .json(body)
            .send()
            .await
            .and_then(|response| response.error_for_status());
        match result {
            Ok(response) => match response.json::<T>().await {
                Ok(value) => {
                    if official {
                        OFFICIAL_OK.store(true, Ordering::Relaxed);
                    }
                    return Ok(value);
                }
                Err(error) => last = Some(anyhow!("Modrinth: ответ не разобран ({error})")),
            },
            Err(error) => last = Some(anyhow!("Modrinth недоступен: {error}")),
        }
    }
    Err(last.unwrap_or_else(|| anyhow!("Modrinth недоступен")))
}

#[cfg(test)]
mod tests {
    #[test]
    fn mirror_is_primary_and_official_is_fallback() {
        let urls = super::urls("search");
        assert_eq!(urls[0], "https://modrinth.black/v2/search");
        assert_eq!(urls[1], "https://api.modrinth.com/v2/search");
    }

    #[test]
    fn paths_are_normalized_once() {
        assert_eq!(
            super::urls("/project/sodium")[0],
            "https://modrinth.black/v2/project/sodium"
        );
    }

    #[test]
    #[ignore = "live Modrinth network check"]
    fn live_search_uses_fallback_when_mirror_is_unavailable() {
        tauri::async_runtime::block_on(async {
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .build()
                .unwrap();
            let value: serde_json::Value = super::get_json(
                &client,
                "search",
                &[("query", "sodium".into()), ("limit", "1".into())],
            )
            .await
            .unwrap();
            assert_eq!(value["hits"].as_array().map(Vec::len), Some(1));
        });
    }
}
