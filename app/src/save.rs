//! Progress: the same save as the JS game ever kept, never another key or shape (players' saves
//! live there): localStorage `latka-progress-1`, a JSON object of clears per level id
//! (`{"shamash":2,"cheese":1}`). Natively, the same JSON in a file (`LATKA_SAVE`, else
//! `latka-progress-1.json` in the working directory).

use std::collections::BTreeMap;

use bevy::prelude::*;

pub const KEY: &str = "latka-progress-1";

#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct Progress {
    pub clears: BTreeMap<String, u32>,
}

impl Progress {
    pub fn cleared(&self, id: &str) -> bool {
        self.clears.get(id).copied().unwrap_or(0) > 0
    }

    /// A win: one more clear of `id`, saved at once.
    pub fn clear(&mut self, id: &str) {
        *self.clears.entry(id.to_string()).or_insert(0) += 1;
        store(&self.to_json());
    }

    pub fn load() -> Self {
        load().map(|s| Self::from_json(&s)).unwrap_or_default()
    }

    /// The JS game's `JSON.stringify(progress)`: ids in the order they were added there, but
    /// any order reads back the same.
    pub fn to_json(&self) -> String {
        let body: Vec<String> = self.clears.iter().map(|(k, v)| format!("\"{}\":{}", k.replace('"', ""), v)).collect();
        format!("{{{}}}", body.join(","))
    }

    /// Reads what the JS wrote (a flat object of numbers). Anything else is ignored, never lost
    /// on its own: only a later clear rewrites the save.
    pub fn from_json(s: &str) -> Self {
        let mut clears = BTreeMap::new();
        let s = s.trim().trim_start_matches('{').trim_end_matches('}');
        for pair in s.split(',') {
            let mut kv = pair.splitn(2, ':');
            let (Some(k), Some(v)) = (kv.next(), kv.next()) else { continue };
            let k = k.trim().trim_matches('"');
            let v = v.trim().trim_end_matches(".0");
            if let Ok(n) = v.parse::<f64>() && !k.is_empty() {
                clears.insert(k.to_string(), n.max(0.0) as u32);
            }
        }
        Progress { clears }
    }
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(target_arch = "wasm32")]
fn load() -> Option<String> {
    storage()?.get_item(KEY).ok()?
}

#[cfg(target_arch = "wasm32")]
fn store(s: &str) {
    if let Some(st) = storage() {
        let _ = st.set_item(KEY, s);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn path() -> std::path::PathBuf {
    std::env::var_os("LATKA_SAVE").map(Into::into).unwrap_or_else(|| format!("{KEY}.json").into())
}

#[cfg(not(target_arch = "wasm32"))]
fn load() -> Option<String> {
    std::fs::read_to_string(path()).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn store(s: &str) {
    let _ = std::fs::write(path(), s);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_what_the_js_wrote() {
        let p = Progress::from_json(r#"{"cheese":1,"dreidel":3,"shamash":1}"#);
        assert_eq!(p.clears.get("dreidel"), Some(&3));
        assert!(p.cleared("shamash") && !p.cleared("fire"));
        assert_eq!(Progress::from_json(&p.to_json()), p);
        assert_eq!(Progress::from_json("garbage"), Progress::default());
        assert_eq!(Progress::from_json("{}"), Progress::default());
    }
}
