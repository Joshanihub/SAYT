use serde::{Deserialize, Serialize};

const ENDPOINT: &str = "https://soundiiz.com/go/import-playlist";
const MAX_TRACKS: usize = 200;
const MAX_PAYLOAD_BYTES: usize = 10 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundiizTrack {
    pub title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artists: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isrc: Option<String>,
}

#[derive(Serialize)]
struct SoundiizPayload {
    title: String,
    #[serde(rename = "sourceName")]
    source_name: &'static str,
    tracklist: Vec<SoundiizTrack>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundiizHandoff {
    pub share_url: String,
    pub expires_at: i64,
    pub accepted_tracks: usize,
}

fn payload(title: String, tracks: Vec<SoundiizTrack>) -> Result<SoundiizPayload, String> {
    if title.trim().is_empty() {
        return Err("Enter a playlist name before creating a Soundiiz link.".into());
    }
    if tracks.is_empty() || tracks.len() > MAX_TRACKS {
        return Err("Soundiiz accepts between 1 and 200 tracks per handoff.".into());
    }
    if tracks.iter().any(|track| track.title.trim().is_empty()) {
        return Err("Every Soundiiz track needs a title.".into());
    }
    let value = SoundiizPayload {
        title: title.trim().into(),
        source_name: "SAYT",
        tracklist: tracks,
    };
    let encoded = serde_json::to_vec(&value)
        .map_err(|_| "Could not prepare the Soundiiz tracklist.".to_string())?;
    if encoded.len() > MAX_PAYLOAD_BYTES {
        return Err("The Soundiiz request exceeds its 10 MiB limit.".into());
    }
    Ok(value)
}

fn parse_response(
    value: serde_json::Value,
    expected_tracks: usize,
    now_seconds: i64,
) -> Result<SoundiizHandoff, String> {
    if value.get("status").and_then(serde_json::Value::as_str) != Some("success") {
        return Err(value
            .get("message")
            .and_then(serde_json::Value::as_str)
            .map(|message| format!("Soundiiz rejected the tracklist: {message}"))
            .unwrap_or_else(|| "Soundiiz did not confirm the import link.".into()));
    }
    let share_url = value
        .get("shareUrl")
        .and_then(serde_json::Value::as_str)
        .filter(|url| url.starts_with("https://soundiiz.com/go/import-playlist/"))
        .ok_or("Soundiiz returned no usable import link.")?
        .to_owned();
    let expires_at = value
        .get("expiresAt")
        .and_then(serde_json::Value::as_i64)
        .ok_or("Soundiiz returned no link expiry.")?;
    if expires_at <= now_seconds {
        return Err("Soundiiz returned an already expired import link. Try again.".into());
    }
    let accepted_tracks = value
        .get("nbTracks")
        .and_then(serde_json::Value::as_u64)
        .and_then(|count| usize::try_from(count).ok())
        .ok_or("Soundiiz returned no accepted track count.")?;
    if accepted_tracks != expected_tracks {
        return Err(format!(
            "Soundiiz accepted {accepted_tracks} of {expected_tracks} tracks."
        ));
    }
    Ok(SoundiizHandoff {
        share_url,
        expires_at,
        accepted_tracks,
    })
}

#[tauri::command]
pub async fn soundiiz_create_import_link(
    title: String,
    tracks: Vec<SoundiizTrack>,
) -> Result<SoundiizHandoff, String> {
    let request = payload(title, tracks)?;
    let expected_tracks = request.tracklist.len();
    let response = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|_| "Could not prepare a connection to Soundiiz.".to_string())?
        .post(ENDPOINT)
        .json(&request)
        .send()
        .await
        .map_err(|_| "Soundiiz did not respond. Check the connection and try again.".to_string())?;
    let status = response.status();
    let body: serde_json::Value = response.json().await.map_err(|_| {
        format!(
            "Soundiiz returned an unreadable response (HTTP {}).",
            status.as_u16()
        )
    })?;
    if !status.is_success() {
        return Err(body
            .get("message")
            .and_then(serde_json::Value::as_str)
            .map(|message| format!("Soundiiz returned HTTP {}: {message}", status.as_u16()))
            .unwrap_or_else(|| format!("Soundiiz returned HTTP {}. Try again.", status.as_u16())));
    }
    parse_response(body, expected_tracks, unix_now_seconds())
}

fn unix_now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .min(i64::MAX as u64) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(title: &str) -> SoundiizTrack {
        SoundiizTrack {
            title: title.into(),
            artists: vec!["Artist".into()],
            album: None,
            isrc: None,
        }
    }

    #[test]
    fn builds_documented_payload_and_omits_unknown_metadata() {
        let request = payload("Set".into(), vec![track("One")]).unwrap();
        let value = serde_json::to_value(request).unwrap();
        assert_eq!(value["title"], "Set");
        assert_eq!(value["sourceName"], "SAYT");
        assert_eq!(value["tracklist"][0]["artists"][0], "Artist");
        assert!(value["tracklist"][0].get("album").is_none());
        assert!(value["tracklist"][0].get("isrc").is_none());
    }

    #[test]
    fn enforces_track_count_and_required_titles() {
        assert!(payload("Set".into(), vec![]).is_err());
        assert!(payload("Set".into(), vec![track("x"); 201]).is_err());
        assert!(payload("Set".into(), vec![track("")]).is_err());
        assert!(payload(" ".into(), vec![track("x")]).is_err());
        assert!(payload("Set".into(), vec![track("x"); 200]).is_ok());
    }

    #[test]
    fn rejects_failed_or_expired_handoffs() {
        assert!(parse_response(
            serde_json::json!({"status":"error","message":"Invalid tracklist"}),
            1,
            100
        )
        .is_err());
        let expired = serde_json::json!({"status":"success","shareUrl":"https://soundiiz.com/go/import-playlist/abc","expiresAt":100,"nbTracks":1});
        assert!(parse_response(expired, 1, 100).is_err());
    }

    #[test]
    fn accepts_only_confirmed_count_and_valid_link() {
        let value = serde_json::json!({"status":"success","shareUrl":"https://soundiiz.com/go/import-playlist/abc","expiresAt":200,"nbTracks":1});
        assert_eq!(parse_response(value, 1, 100).unwrap().accepted_tracks, 1);
        let wrong_count = serde_json::json!({"status":"success","shareUrl":"https://soundiiz.com/go/import-playlist/abc","expiresAt":200,"nbTracks":0});
        assert!(parse_response(wrong_count, 1, 100).is_err());
    }
}
