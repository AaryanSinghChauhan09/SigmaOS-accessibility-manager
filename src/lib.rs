//! SigmaOS accessibility-manager — desktop accessibility features.
//!
//! Manages screen reader, magnifier, high contrast, text-to-speech,
//! keyboard navigation, and other accessibility features.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AccessibilityError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Feature not found: {0}")]
    FeatureNotFound(String),
}

/// Accessibility feature type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum FeatureType {
    ScreenReader,
    Magnifier,
    HighContrast,
    TextToSpeech,
    KeyboardNavigation,
    VoiceControl,
    BrailleDisplay,
}

/// Accessibility feature.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    /// Feature ID.
    pub id: String,
    /// Feature type.
    pub kind: FeatureType,
    /// Feature name.
    pub name: String,
    /// Description.
    pub description: String,
    /// Enabled.
    pub enabled: bool,
    /// Configuration.
    pub config: HashMap<String, String>,
}

/// Accessibility manager state.
pub struct AccessibilityManager {
    /// Features.
    pub features: HashMap<String, Feature>,
    /// State file path.
    pub state_path: PathBuf,
}

impl AccessibilityManager {
    pub fn new(state_path: PathBuf) -> Result<Self, AccessibilityError> {
        let mut features = HashMap::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                features: Vec<Feature>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for f in p.features {
                    features.insert(f.id.clone(), f);
                }
            }
        }

        Ok(Self {
            features,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), AccessibilityError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            features: Vec<&'a Feature>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            features: self.features.values().collect(),
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_feature(&mut self, feature: Feature) {
        self.features.insert(feature.id.clone(), feature);
    }

    pub fn remove_feature(&mut self, id: &str) -> Result<(), AccessibilityError> {
        self.features
            .remove(id)
            .ok_or_else(|| AccessibilityError::FeatureNotFound(id.to_string()))?;
        Ok(())
    }

    pub fn enable_feature(&mut self, id: &str) -> Result<(), AccessibilityError> {
        let feature = self
            .features
            .get_mut(id)
            .ok_or_else(|| AccessibilityError::FeatureNotFound(id.to_string()))?;
        feature.enabled = true;
        Ok(())
    }

    pub fn disable_feature(&mut self, id: &str) -> Result<(), AccessibilityError> {
        let feature = self
            .features
            .get_mut(id)
            .ok_or_else(|| AccessibilityError::FeatureNotFound(id.to_string()))?;
        feature.enabled = false;
        Ok(())
    }

    pub fn set_config(
        &mut self,
        id: &str,
        key: String,
        value: String,
    ) -> Result<(), AccessibilityError> {
        let feature = self
            .features
            .get_mut(id)
            .ok_or_else(|| AccessibilityError::FeatureNotFound(id.to_string()))?;
        feature.config.insert(key, value);
        Ok(())
    }

    pub fn get_feature(&self, id: &str) -> Option<&Feature> {
        self.features.get(id)
    }

    pub fn features_by_type(&self, kind: &FeatureType) -> Vec<&Feature> {
        self.features.values().filter(|f| &f.kind == kind).collect()
    }

    pub fn enabled_features(&self) -> Vec<&Feature> {
        self.features.values().filter(|f| f.enabled).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("accessibility.json");
        let mgr = AccessibilityManager::new(path).unwrap();
        assert_eq!(mgr.features.len(), 0);
    }

    #[test]
    fn test_add_feature() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("accessibility.json");
        let mut mgr = AccessibilityManager::new(path).unwrap();
        let feature = Feature {
            id: "screen-reader".to_string(),
            kind: FeatureType::ScreenReader,
            name: "Screen Reader".to_string(),
            description: "Text-to-speech for screen reading".to_string(),
            enabled: false,
            config: HashMap::new(),
        };
        mgr.add_feature(feature);
        assert_eq!(mgr.features.len(), 1);
    }

    #[test]
    fn test_enable_disable() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("accessibility.json");
        let mut mgr = AccessibilityManager::new(path).unwrap();
        mgr.add_feature(Feature {
            id: "screen-reader".to_string(),
            kind: FeatureType::ScreenReader,
            name: "Screen Reader".to_string(),
            description: "Text-to-speech".to_string(),
            enabled: false,
            config: HashMap::new(),
        });
        mgr.enable_feature("screen-reader").unwrap();
        assert!(mgr.get_feature("screen-reader").unwrap().enabled);
        mgr.disable_feature("screen-reader").unwrap();
        assert!(!mgr.get_feature("screen-reader").unwrap().enabled);
    }

    #[test]
    fn test_set_config() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("accessibility.json");
        let mut mgr = AccessibilityManager::new(path).unwrap();
        mgr.add_feature(Feature {
            id: "magnifier".to_string(),
            kind: FeatureType::Magnifier,
            name: "Magnifier".to_string(),
            description: "Screen magnification".to_string(),
            enabled: false,
            config: HashMap::new(),
        });
        mgr.set_config("magnifier", "zoom".to_string(), "2.0".to_string())
            .unwrap();
        assert_eq!(
            mgr.get_feature("magnifier").unwrap().config.get("zoom"),
            Some(&"2.0".to_string())
        );
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("accessibility.json");
        let mut mgr = AccessibilityManager::new(path.clone()).unwrap();
        mgr.add_feature(Feature {
            id: "screen-reader".to_string(),
            kind: FeatureType::ScreenReader,
            name: "Screen Reader".to_string(),
            description: "Text-to-speech".to_string(),
            enabled: false,
            config: HashMap::new(),
        });
        mgr.save().unwrap();
        let loaded = AccessibilityManager::new(path).unwrap();
        assert_eq!(loaded.features.len(), 1);
    }
}
