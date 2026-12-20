use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerProfile {
    Eco,
    Balanced,
    Performance,
}

impl PowerProfile {
    pub fn name(self) -> &'static str {
        match self {
            PowerProfile::Eco => "Eco",
            PowerProfile::Balanced => "Balanced",
            PowerProfile::Performance => "Performance",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Eco" => Some(PowerProfile::Eco),
            "Balanced" => Some(PowerProfile::Balanced),
            "Performance" => Some(PowerProfile::Performance),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerConfig {
    pub profile: PowerProfile,
    pub suspend_inactive_tabs: bool,
    pub inactivity_threshold_secs: u64,
}

impl Default for PowerConfig {
    fn default() -> Self {
        Self {
            profile: PowerProfile::Balanced,
            suspend_inactive_tabs: true,
            inactivity_threshold_secs: 300,
        }
    }
}

impl PowerConfig {
    pub fn apply_profile(&mut self, profile: PowerProfile) {
        self.profile = profile;
        match profile {
            PowerProfile::Eco => {
                self.suspend_inactive_tabs = true;
                self.inactivity_threshold_secs = 120;
            }
            PowerProfile::Balanced => {
                self.suspend_inactive_tabs = true;
                self.inactivity_threshold_secs = 300;
            }
            PowerProfile::Performance => {
                self.suspend_inactive_tabs = false;
                self.inactivity_threshold_secs = 1800;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_names_roundtrip() {
        for p in [PowerProfile::Eco, PowerProfile::Balanced, PowerProfile::Performance] {
            assert_eq!(PowerProfile::from_name(p.name()), Some(p));
        }
        assert_eq!(PowerProfile::from_name("nonsense"), None);
    }
}
