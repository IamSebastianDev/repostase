use super::built_in_ecosystems::built_in_ecosystems;
use super::ecosystem::Ecosystem;
use super::rules::{CustomRule, Rules};
use crate::rebuild::no_recipe;

// Rules only decide which folders are candidates. Every candidate still has to
// pass the same safety checks.
/// Returns the toolchains to sweep, as the rules have them.
pub fn allowlist(rules: &Rules) -> Vec<Ecosystem> {
    let built_in = built_in_ecosystems().into_iter().filter(|ecosystem| is_enabled(ecosystem, rules));
    let custom = rules.custom.iter().map(to_ecosystem);

    built_in.chain(custom).collect()
}

/// Returns whether a built-in toolchain is switched on.
pub(super) fn is_enabled(ecosystem: &Ecosystem, rules: &Rules) -> bool {
    rules.toggled.get(&ecosystem.name).copied().unwrap_or(ecosystem.default_on)
}

fn to_ecosystem(rule: &CustomRule) -> Ecosystem {
    let (markers, directories) = (vec![rule.marker.clone()], vec![rule.directory.clone()]);

    Ecosystem { name: "Custom".to_owned(), markers, directories, recipe: no_recipe, default_on: true }
}
