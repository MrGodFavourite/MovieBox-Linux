pub mod adapter;
pub mod aggregator;
pub mod client;
pub mod models;
pub mod nuvio;
pub mod torrent;

pub use adapter::{
    meta_detail_to_media_details, meta_to_catalog_item, release_to_playback_source,
    stream_item_to_release,
};
pub use aggregator::{
    AddonStreamState, AddonStreamStatus, StreamAggregation, aggregate_streams,
    aggregate_streams_detailed, aggregate_streams_progressive, extract_addon_name_from_label,
    mirror_matches_addon, release_matches_addon,
};
pub use client::AddonClient;
pub use models::{AddonManifest, InstalledAddon, MetaDetail, MetaItem, StreamItem};

use crate::providers::models::{CatalogItem, MediaDetails, ProviderError, ProviderKind};
use crate::providers::{Provider, ProviderCapabilities};

impl Provider for AddonClient {
    fn id(&self) -> ProviderKind {
        ProviderKind::Addons
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            supports_search: true,
            supports_pagination: false,
            supports_series: true,
            supports_subtitles: true,
            supports_homepage: false,
        }
    }

    async fn search(&self, query: &str, _page: usize) -> Result<Vec<CatalogItem>, ProviderError> {
        let addons = tokio::task::spawn_blocking(crate::config::load_addons)
            .await
            .unwrap_or_default();
        let catalog_addons: Vec<_> = addons
            .iter()
            .filter(|a| a.enabled && (a.provides_meta || a.provides_catalog))
            .collect();

        if catalog_addons.is_empty() {
            return Err(ProviderError::Unavailable(
                "No catalog/metadata addon enabled. Open /config to configure one.".to_string(),
            ));
        }

        let mut combined = Vec::new();
        for addon in catalog_addons {
            let base_url = Self::base_addon_url(&addon.manifest_url);
            let (movies_res, series_res) = tokio::join!(
                self.fetch_catalog_search(&base_url, "movie", "top", query),
                self.fetch_catalog_search(&base_url, "series", "top", query),
            );
            if let Ok(movies) = movies_res {
                combined.extend(movies);
            }
            if let Ok(series) = series_res {
                combined.extend(series);
            }
            if !combined.is_empty() {
                break;
            }
        }

        let mut seen = std::collections::HashSet::new();
        Ok(combined
            .into_iter()
            .filter(|m| seen.insert(m.id.clone()))
            .map(|m| adapter::meta_to_catalog_item(&m))
            .collect())
    }

    async fn details(&self, id: &str) -> Result<MediaDetails, ProviderError> {
        let (type_hint, clean_id) = match id.split_once(':') {
            Some((prefix, rest))
                if ["movie", "series", "tv", "anime", "other"]
                    .contains(&prefix.to_ascii_lowercase().as_str()) =>
            {
                (Some(prefix.to_ascii_lowercase()), rest)
            }
            _ => (None, id),
        };

        let addons = tokio::task::spawn_blocking(crate::config::load_addons)
            .await
            .unwrap_or_default();
        let mut target_addons: Vec<_> = addons
            .iter()
            .filter(|a| a.enabled && a.provides_meta)
            .collect();

        for addon in &addons {
            if addon.enabled
                && !target_addons
                    .iter()
                    .any(|m| m.manifest_url == addon.manifest_url)
            {
                target_addons.push(addon);
            }
        }

        let types_to_try: Vec<&str> = if let Some(hint) = &type_hint {
            let mut types = vec![hint.as_str()];
            for t in ["series", "movie", "tv", "anime", "other"] {
                if !types.contains(&t) {
                    types.push(t);
                }
            }
            types
        } else {
            vec!["series", "movie", "tv", "anime", "other"]
        };

        // Ask every metadata addon at once and keep the richest answer: an addon
        // that has not caught up with a new season must not hide the one that has.
        let hint_ref = &type_hint;
        let types_ref = &types_to_try;
        let lookups = target_addons.iter().map(move |addon| {
            let base_url = Self::base_addon_url(&addon.manifest_url);
            async move {
                let mut fallback: Option<models::MetaDetail> = None;
                for t in types_ref.iter() {
                    let Ok(d) = self.fetch_meta(&base_url, t, clean_id).await else {
                        continue;
                    };
                    let has_valid_id = d.id == clean_id;
                    let has_title = !d.name.trim().is_empty()
                        || d.title.as_deref().is_some_and(|t| !t.trim().is_empty());
                    if !(has_valid_id && has_title) {
                        continue;
                    }
                    let series_like = !d.videos.is_empty()
                        || d.r#type.eq_ignore_ascii_case("series")
                        || d.r#type.eq_ignore_ascii_case("tv");
                    let movie_match = hint_ref.as_deref() == Some("movie")
                        && d.r#type.eq_ignore_ascii_case("movie");
                    if series_like || movie_match {
                        return (Some(d), true);
                    }
                    if fallback.is_none() {
                        fallback = Some(d);
                    }
                }
                (fallback, false)
            }
        });
        let results = futures::future::join_all(lookups).await;

        let mut primaries: Vec<models::MetaDetail> = Vec::new();
        let mut best_fallback: Option<models::MetaDetail> = None;
        for (detail, primary) in results {
            let Some(d) = detail else { continue };
            if primary {
                primaries.push(d);
            } else if best_fallback.is_none() {
                best_fallback = Some(d);
            }
        }

        // Base = the addon with the most episodes. Episodes the others have and
        // the base lacks (e.g. a brand-new season) are added on top of it.
        let mut best_primary: Option<models::MetaDetail> = None;
        if !primaries.is_empty() {
            let mut base_idx = 0;
            for (i, d) in primaries.iter().enumerate() {
                if d.videos.len() > primaries[base_idx].videos.len() {
                    base_idx = i;
                }
            }
            let mut base = primaries.remove(base_idx);
            merge_meta_videos(&mut base, &primaries);
            best_primary = Some(base);
        }

        if let Some(d) = best_primary.or(best_fallback) {
            let mut details = adapter::meta_detail_to_media_details(&d);
            if let Some(hint) = &type_hint {
                details.id.value = format!("{hint}:{clean_id}");
            }
            return Ok(details);
        }

        Err(ProviderError::NotFound)
    }
}

fn video_key(v: &models::MetaVideo) -> (usize, usize) {
    (
        v.season.unwrap_or(1),
        v.episode.or(v.number).unwrap_or(1),
    )
}

/// Adds episodes from `others` that `base` does not have, and fills blank
/// titles/overviews/thumbnails of episodes it already has.
fn merge_meta_videos(base: &mut models::MetaDetail, others: &[models::MetaDetail]) {
    for other in others {
        for v in &other.videos {
            let key = video_key(v);
            if let Some(existing) = base.videos.iter_mut().find(|b| video_key(b) == key) {
                if existing.title.is_none() && existing.name.is_none() {
                    existing.title = v.title.clone();
                    existing.name = v.name.clone();
                }
                if existing.overview.is_none() && existing.description.is_none() {
                    existing.overview = v.overview.clone();
                    existing.description = v.description.clone();
                }
                if existing.thumbnail.is_none() {
                    existing.thumbnail = v.thumbnail.clone();
                }
                if existing.released.is_none() {
                    existing.released = v.released.clone();
                }
            } else {
                base.videos.push(v.clone());
            }
        }
    }
}
