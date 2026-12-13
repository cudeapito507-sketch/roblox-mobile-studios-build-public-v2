//! Public Roblox Mobile Studios shared-games catalog.
//! Only public metadata is read; no session, bearer token, or Supabase key is used.

use std::time::Duration;

use serde::Deserialize;

const MAX_GAMES: usize = 48;

/// Public site origin used by the released Android build. A build can still
/// override it with `RMSSTUDIO_PUBLIC_ORIGIN`; no credential is embedded.
fn public_origin() -> Option<&'static str> {
    option_env!("RMSSTUDIO_PUBLIC_ORIGIN").or(Some("https://roblox-mobile-studios.vercel.app"))
}

#[derive(Clone, Debug, Deserialize)]
pub struct SharedGame {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(rename = "fileExtension")]
    pub file_extension: String,
    #[serde(rename = "fileUrl")]
    pub file_url: String,
    #[serde(rename = "ownerName", default)]
    pub owner_name: String,
}

pub fn endpoint() -> Option<String> {
    let origin = public_origin()?.trim().trim_end_matches('/');
    (!origin.is_empty() && origin.starts_with("https://"))
        .then(|| format!("{origin}/api/shared-games?limit={MAX_GAMES}"))
}

pub fn configured() -> bool {
    endpoint().is_some()
}

pub fn fetch() -> Result<Vec<SharedGame>, String> {
    let url = endpoint().ok_or_else(|| {
        "A origem pública do site ainda não foi configurada neste build (RMSSTUDIO_PUBLIC_ORIGIN).".to_string()
    })?;
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(12)))
        .build();
    let mut response = rustudio_account::http::agent(config)
        .get(&url)
        .header("Accept", "application/json")
        .call()
        .map_err(|e| format!("Não foi possível consultar Jogos Compartilhados: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("A API de Jogos Compartilhados respondeu HTTP {}.", response.status()));
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_string()
        .map_err(|e| format!("Resposta inválida da API pública: {e}"))?;
    let envelope: Envelope = serde_json::from_str(&body).map_err(|e| format!("JSON inválido da API pública: {e}"))?;
    Ok(envelope
        .games
        .into_iter()
        .filter(|g| is_supported_extension(&g.file_extension) && g.file_url.starts_with("https://"))
        .take(MAX_GAMES)
        .collect())
}

#[derive(Deserialize)]
struct Envelope {
    #[serde(default)]
    games: Vec<SharedGame>,
}

pub fn is_supported_extension(extension: &str) -> bool {
    matches!(extension.trim().trim_start_matches('.').to_ascii_lowercase().as_str(), "rbxl" | "rbxlx" | "rbxm" | "rbxmx")
}

#[cfg(test)]
mod tests {
    use super::is_supported_extension;

    #[test]
    fn accepts_supported_place_and_model_formats() {
        for ext in ["rbxl", ".rbxlx", "RBXM", "rbxmx"] {
            assert!(is_supported_extension(ext));
        }
    }

    #[test]
    fn rejects_non_roblox_formats() {
        for ext in ["zip", "exe", "", "rbxl.json"] {
            assert!(!is_supported_extension(ext));
        }
    }
}
