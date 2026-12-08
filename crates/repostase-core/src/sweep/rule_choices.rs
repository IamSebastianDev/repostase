use serde::Serialize;

use super::allowlist::is_enabled;
use super::built_in_ecosystems::built_in_ecosystems;
use super::rules::Rules;

/// A built-in toolchain as the settings show it.
#[derive(Serialize)]
pub struct RuleChoice {
    pub name: String,
    pub markers: Vec<String>,
    pub directories: Vec<String>,
    pub enabled: bool,
}

/// Returns every built-in toolchain and whether the rules have it on.
pub fn rule_choices(rules: &Rules) -> Vec<RuleChoice> {
    let mut choices = Vec::new();

    for ecosystem in built_in_ecosystems() {
        let enabled = is_enabled(&ecosystem, rules);
        let (name, markers, directories) = (ecosystem.name, ecosystem.markers, ecosystem.directories);
        choices.push(RuleChoice { name, markers, directories, enabled });
    }

    choices
}
