use std::sync::Arc;

use futures::io::AsyncReadExt;
use gpui_kit::http_client::{AsyncBody, HttpClient, HttpRequestExt};
use gpui_kit::{Context, Window};
use serde::Deserialize;

use super::state::MainWindow;

const RELEASE_API: &str = "https://api.github.com/repos/VoltCoreLabs/WordVolt/releases?per_page=20";

#[derive(Clone, Debug, Default)]
pub enum State {
    #[default]
    Idle,
    Checking,
    Current,
    Available {
        tag: String,
        url: String,
    },
    Failed,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    draft: bool,
}

fn version(tag: &str) -> Option<((u64, u64, u64), bool)> {
    let tag = tag.strip_prefix('v').unwrap_or(tag);
    let (core, prerelease) = tag
        .split_once('-')
        .map_or((tag, false), |(core, _)| (core, true));
    let mut parts = core.split('.').map(str::parse::<u64>);
    Some((
        (
            parts.next()?.ok()?,
            parts.next()?.ok()?,
            parts.next()?.ok()?,
        ),
        prerelease,
    ))
}

fn is_newer(current: &str, latest: &str) -> bool {
    matches!((version(current), version(latest)), (Some((current, current_pre)), Some((latest, latest_pre))) if latest > current || (latest == current && current_pre && !latest_pre))
}

fn newest_release(releases: Vec<Release>) -> Option<Release> {
    releases
        .into_iter()
        .filter(|release| !release.draft && version(&release.tag_name).is_some())
        .reduce(|best, next| {
            if is_newer(&best.tag_name, &next.tag_name) {
                next
            } else {
                best
            }
        })
}

async fn latest_release(client: Arc<dyn HttpClient>) -> anyhow::Result<Release> {
    let request = gpui_kit::http_client::Request::builder()
        .uri(RELEASE_API)
        .timeout(std::time::Duration::from_secs(10))
        .header("User-Agent", "WordVolt")
        .header("Accept", "application/vnd.github+json")
        .body(AsyncBody::empty())?;
    let mut response = client.send(request).await?;
    if !response.status().is_success() {
        anyhow::bail!("GitHub API returned {}", response.status());
    }
    let mut body = Vec::new();
    response.body_mut().read_to_end(&mut body).await?;
    let releases: Vec<Release> = serde_json::from_slice(&body)?;
    newest_release(releases).ok_or_else(|| anyhow::anyhow!("no published releases found"))
}

impl MainWindow {
    pub fn check_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.update_state = State::Checking;
        cx.notify();
        let client = cx.http_client();
        cx.spawn_in(window, async move |this, cx| {
            let result = latest_release(client).await;
            this.update_in(cx, |this, _, cx| {
                this.update_state = match result {
                    Ok(release) => {
                        if is_newer(env!("CARGO_PKG_VERSION"), &release.tag_name) {
                            State::Available {
                                tag: release.tag_name,
                                url: release.html_url,
                            }
                        } else {
                            State::Current
                        }
                    }
                    _ => State::Failed,
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::{is_newer, version};

    #[test]
    fn compares_release_versions_and_ignores_suffixes() {
        assert!(is_newer("0.1.0", "v0.2.0"));
        assert!(is_newer("0.1.9", "0.1.10"));
        assert!(is_newer("v0.2.0-beta.1", "0.2.0"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("1.0.0", "0.99.99"));
        assert_eq!(version("v0.3.0-beta.1"), Some(((0, 3, 0), true)));
        assert_eq!(version("latest"), None);
    }

    #[test]
    fn skips_drafts_and_selects_highest_published_release() {
        use super::{Release, newest_release};

        let releases = [("v0.3.0", false), ("v0.9.0", true), ("v0.2.0", false)]
            .into_iter()
            .map(|(tag_name, draft)| Release {
                tag_name: tag_name.into(),
                html_url: format!("https://example.test/{tag_name}"),
                draft,
            })
            .collect();
        assert_eq!(newest_release(releases).unwrap().tag_name, "v0.3.0");
    }
}
