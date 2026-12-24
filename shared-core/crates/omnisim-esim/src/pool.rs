// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

//! Multi-eUICC, unlimited-profile pool with search, tags, favorites,
//! pagination, and per-chip active-ICCID isolation.

use std::collections::BTreeMap;

use crate::parser::{EsimError, EsimProfile};

/// User-defined metadata attached to any eSIM profile (keyed by ICCID).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfileMeta {
    pub tags: Vec<String>,
    pub region: Option<String>,
    pub favorite: bool,
    pub last_used_ms: Option<u64>,
}

/// One physical eUICC chip (e.g., phone SIM slot ESTK/5ber/9eSIM, USB reader, EC20 modem).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EuiccChip {
    pub eid: String,
    pub label: String,
    pub slot_label: String,
    pub free_nvram_bytes: Option<u64>,
    pub active_iccid: Option<String>,
    pub profiles: Vec<EsimProfile>,
}

impl EuiccChip {
    pub fn new(
        eid: impl Into<String>,
        label: impl Into<String>,
        slot_label: impl Into<String>,
    ) -> Self {
        Self {
            eid: eid.into(),
            label: label.into(),
            slot_label: slot_label.into(),
            free_nvram_bytes: None,
            active_iccid: None,
            profiles: Vec::new(),
        }
    }
}

/// Flattened search/page item combining chip, profile, and user metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolEntry {
    pub eid: String,
    pub chip_label: String,
    pub profile: EsimProfile,
    pub meta: ProfileMeta,
}

/// Flexible filter + pagination query for large (50–1000+) eSIM libraries.
#[derive(Debug, Clone, Default)]
pub struct EsimQuery {
    pub text: Option<String>,
    pub tag: Option<String>,
    pub region: Option<String>,
    pub eid: Option<String>,
    pub enabled_only: bool,
    pub favorites_only: bool,
    pub offset: usize,
    pub limit: usize,
}

/// Paginated search result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EsimPage {
    pub items: Vec<PoolEntry>,
    pub total: usize,
    pub offset: usize,
    pub limit: usize,
}

/// Scales eSIM management across arbitrarily many eUICC chips and profiles.
#[derive(Debug, Clone, Default)]
pub struct EsimPool {
    chips: BTreeMap<String, EuiccChip>,
    metadata: BTreeMap<String, ProfileMeta>,
}

impl EsimPool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn upsert_chip(&mut self, chip: EuiccChip) {
        let active = chip
            .profiles
            .iter()
            .find(|p| p.enabled)
            .map(|p| p.iccid.clone())
            .or_else(|| chip.active_iccid.clone());
        let mut chip = chip;
        chip.active_iccid = active;
        self.chips.insert(chip.eid.clone(), chip);
    }

    pub fn chip_count(&self) -> usize {
        self.chips.len()
    }

    pub fn total_profiles(&self) -> usize {
        self.chips.values().map(|c| c.profiles.len()).sum()
    }

    pub fn chip(&self, eid: &str) -> Option<&EuiccChip> {
        self.chips.get(eid)
    }

    pub fn replace_profiles(&mut self, eid: &str, profiles: Vec<EsimProfile>) -> Result<(), EsimError> {
        let chip = self
            .chips
            .get_mut(eid)
            .ok_or_else(|| EsimError::ProfileNotFound(format!("unknown eUICC EID: {eid}")))?;
        chip.active_iccid = profiles
            .iter()
            .find(|p| p.enabled)
            .map(|p| p.iccid.clone());
        chip.profiles = profiles;
        Ok(())
    }

    pub fn set_meta(&mut self, iccid: impl Into<String>, meta: ProfileMeta) {
        self.metadata.insert(iccid.into(), meta);
    }

    pub fn toggle_favorite(&mut self, iccid: &str) -> bool {
        let entry = self.metadata.entry(iccid.to_string()).or_default();
        entry.favorite = !entry.favorite;
        entry.favorite
    }

    /// Switches the active profile **only within the target eUICC chip**.
    /// Active profiles on all other eUICC chips remain completely untouched.
    pub fn switch_active(
        &mut self,
        eid: &str,
        target_iccid: &str,
        now_ms: u64,
    ) -> Result<(), EsimError> {
        let chip = self
            .chips
            .get_mut(eid)
            .ok_or_else(|| EsimError::ProfileNotFound(format!("unknown eUICC EID: {eid}")))?;
        let mut found = false;
        for p in &mut chip.profiles {
            if p.iccid == target_iccid {
                p.enabled = true;
                found = true;
            } else {
                p.enabled = false;
            }
        }
        if !found {
            return Err(EsimError::ProfileNotFound(target_iccid.to_string()));
        }
        chip.active_iccid = Some(target_iccid.to_string());
        self.metadata
            .entry(target_iccid.to_string())
            .or_default()
            .last_used_ms = Some(now_ms);
        Ok(())
    }

    /// Queries profiles across all (or one) eUICC chips with filtering, sorting, and pagination.
    /// Sort order: favorites first -> enabled/active -> most recently used -> ICCID.
    pub fn query(&self, q: &EsimQuery) -> EsimPage {
        let text_lc = q.text.as_ref().map(|s| s.trim().to_ascii_lowercase());
        let tag_lc = q.tag.as_ref().map(|s| s.trim().to_ascii_lowercase());
        let region_lc = q.region.as_ref().map(|s| s.trim().to_ascii_lowercase());

        let mut matched: Vec<PoolEntry> = Vec::new();
        for chip in self.chips.values() {
            if let Some(eid_filter) = &q.eid {
                if &chip.eid != eid_filter {
                    continue;
                }
            }
            for profile in &chip.profiles {
                if q.enabled_only && !profile.enabled {
                    continue;
                }
                let meta = self
                    .metadata
                    .get(&profile.iccid)
                    .cloned()
                    .unwrap_or_default();
                if q.favorites_only && !meta.favorite {
                    continue;
                }
                if let Some(ref tag) = tag_lc {
                    if !tag.is_empty() && !meta.tags.iter().any(|t| t.to_ascii_lowercase() == *tag) {
                        continue;
                    }
                }
                if let Some(ref region) = region_lc {
                    if !region.is_empty()
                        && meta.region.as_deref().map(|r| r.to_ascii_lowercase()) != Some(region.clone())
                    {
                        continue;
                    }
                }
                if let Some(ref needle) = text_lc {
                    if !needle.is_empty() {
                        let in_iccid = profile.iccid.to_ascii_lowercase().contains(needle);
                        let in_nick = profile
                            .nickname
                            .as_deref()
                            .map(|s| s.to_ascii_lowercase().contains(needle))
                            .unwrap_or(false);
                        let in_provider = profile
                            .provider
                            .as_deref()
                            .map(|s| s.to_ascii_lowercase().contains(needle))
                            .unwrap_or(false);
                        let in_tags = meta
                            .tags
                            .iter()
                            .any(|t| t.to_ascii_lowercase().contains(needle));
                        if !(in_iccid || in_nick || in_provider || in_tags) {
                            continue;
                        }
                    }
                }
                matched.push(PoolEntry {
                    eid: chip.eid.clone(),
                    chip_label: chip.label.clone(),
                    profile: profile.clone(),
                    meta,
                });
            }
        }

        matched.sort_by(|a, b| {
            b.meta
                .favorite
                .cmp(&a.meta.favorite)
                .then_with(|| b.profile.enabled.cmp(&a.profile.enabled))
                .then_with(|| b.meta.last_used_ms.unwrap_or(0).cmp(&a.meta.last_used_ms.unwrap_or(0)))
                .then_with(|| a.profile.iccid.cmp(&b.profile.iccid))
        });

        let total = matched.len();
        let limit = if q.limit == 0 { total } else { q.limit };
        let items = matched
            .into_iter()
            .skip(q.offset)
            .take(limit)
            .collect();

        EsimPage {
            items,
            total,
            offset: q.offset,
            limit,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_profile(iccid: &str, nick: &str, provider: &str, enabled: bool) -> EsimProfile {
        EsimProfile {
            iccid: iccid.to_string(),
            isdp_aid: None,
            nickname: Some(nick.to_string()),
            provider: Some(provider.to_string()),
            enabled,
        }
    }

    #[test]
    fn manages_120_profiles_across_3_chips_with_isolation_search_and_pagination() {
        let mut pool = EsimPool::new();
        for chip_idx in 0..3 {
            let eid = format!("8904903200000000000000000000000{chip_idx}");
            let mut chip = EuiccChip::new(&eid, format!("eUICC-{chip_idx}"), format!("slot-{chip_idx}"));
            for p_idx in 0..40 {
                let iccid = format!("8901{:02}{:014}", chip_idx, p_idx);
                let provider = if p_idx % 2 == 0 { "T-Mobile" } else { "Vodafone" };
                let enabled = p_idx == 0;
                chip.profiles.push(make_profile(
                    &iccid,
                    &format!("Line-{chip_idx}-{p_idx}"),
                    provider,
                    enabled,
                ));
            }
            pool.upsert_chip(chip);
        }

        assert_eq!(pool.chip_count(), 3);
        assert_eq!(pool.total_profiles(), 120);

        let eid0 = "89049032000000000000000000000000";
        let eid1 = "89049032000000000000000000000001";
        let target0 = format!("8901{:02}{:014}", 0, 15);
        let initial1 = format!("8901{:02}{:014}", 1, 0);

        // Switching on chip 0 MUST NOT affect active profile on chip 1.
        pool.switch_active(eid0, &target0, 5_000).unwrap();
        assert_eq!(pool.chip(eid0).unwrap().active_iccid.as_deref(), Some(target0.as_str()));
        assert_eq!(pool.chip(eid1).unwrap().active_iccid.as_deref(), Some(initial1.as_str()));

        // Tag & favorite one profile for bank OTP.
        let bank_iccid = format!("8901{:02}{:014}", 2, 7);
        pool.set_meta(
            &bank_iccid,
            ProfileMeta {
                tags: vec!["bank".to_string(), "otp".to_string()],
                region: Some("US".to_string()),
                favorite: true,
                last_used_ms: Some(9_000),
            },
        );

        let by_tag = pool.query(&EsimQuery {
            tag: Some("otp".to_string()),
            region: Some("us".to_string()),
            ..Default::default()
        });
        assert_eq!(by_tag.total, 1);
        assert_eq!(by_tag.items[0].profile.iccid, bank_iccid);

        // Favorites sort first; pagination slices accurately.
        let page1 = pool.query(&EsimQuery {
            offset: 0,
            limit: 10,
            ..Default::default()
        });
        assert_eq!(page1.total, 120);
        assert_eq!(page1.items.len(), 10);
        assert_eq!(page1.items[0].profile.iccid, bank_iccid);

        let page2 = pool.query(&EsimQuery {
            offset: 10,
            limit: 10,
            ..Default::default()
        });
        assert_eq!(page2.items.len(), 10);
        assert_ne!(page1.items[0].profile.iccid, page2.items[0].profile.iccid);
    }
}
