//! Vanilla's brewing mixes (`PotionBrewing.addVanillaMixes`, Minecraft 26.3), as data.
//!
//! The Horizon SDK has no host call that lists brewing recipes (they are code in vanilla, not
//! data-pack recipes), so the vanilla table is written out here. Mods' own brewing mixes do not
//! show (listed as an SDK gap).

/// The three bottle items a potion can be in, in vanilla's order.
pub const CONTAINERS: [&str; 3] = ["minecraft:potion", "minecraft:splash_potion", "minecraft:lingering_potion"];

/// `(input potion, ingredient item, output potion)`; potion ids without `minecraft:`.
pub fn potion_mixes() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut m: Vec<(&str, &str, &str)> = vec![
        ("water", "glowstone_dust", "thick"),
        ("water", "redstone", "mundane"),
        ("water", "nether_wart", "awkward"),
    ];
    // addStartMix: awkward + item → potion, and water + item → mundane.
    let start = |m: &mut Vec<(&'static str, &'static str, &'static str)>, item: &'static str, potion: &'static str| {
        m.push(("water", item, "mundane"));
        m.push(("awkward", item, potion));
    };
    start(&mut m, "breeze_rod", "wind_charged");
    start(&mut m, "slime_block", "oozing");
    start(&mut m, "stone", "infested");
    start(&mut m, "cobweb", "weaving");
    start(&mut m, "golden_carrot", "night_vision");
    m.push(("night_vision", "redstone", "long_night_vision"));
    m.push(("night_vision", "fermented_spider_eye", "invisibility"));
    m.push(("long_night_vision", "fermented_spider_eye", "long_invisibility"));
    m.push(("invisibility", "redstone", "long_invisibility"));
    start(&mut m, "magma_cream", "fire_resistance");
    m.push(("fire_resistance", "redstone", "long_fire_resistance"));
    start(&mut m, "rabbit_foot", "leaping");
    m.push(("leaping", "redstone", "long_leaping"));
    m.push(("leaping", "glowstone_dust", "strong_leaping"));
    m.push(("leaping", "fermented_spider_eye", "slowness"));
    m.push(("long_leaping", "fermented_spider_eye", "long_slowness"));
    m.push(("slowness", "redstone", "long_slowness"));
    m.push(("slowness", "glowstone_dust", "strong_slowness"));
    m.push(("awkward", "turtle_helmet", "turtle_master"));
    m.push(("turtle_master", "redstone", "long_turtle_master"));
    m.push(("turtle_master", "glowstone_dust", "strong_turtle_master"));
    start(&mut m, "sugar", "swiftness");
    m.push(("swiftness", "redstone", "long_swiftness"));
    m.push(("swiftness", "glowstone_dust", "strong_swiftness"));
    m.push(("swiftness", "fermented_spider_eye", "slowness"));
    m.push(("long_swiftness", "fermented_spider_eye", "long_slowness"));
    start(&mut m, "pufferfish", "water_breathing");
    m.push(("water_breathing", "redstone", "long_water_breathing"));
    start(&mut m, "glistering_melon_slice", "healing");
    m.push(("healing", "glowstone_dust", "strong_healing"));
    m.push(("healing", "fermented_spider_eye", "harming"));
    m.push(("strong_healing", "fermented_spider_eye", "strong_harming"));
    m.push(("harming", "glowstone_dust", "strong_harming"));
    m.push(("poison", "fermented_spider_eye", "harming"));
    m.push(("long_poison", "fermented_spider_eye", "harming"));
    m.push(("strong_poison", "fermented_spider_eye", "strong_harming"));
    start(&mut m, "spider_eye", "poison");
    m.push(("poison", "redstone", "long_poison"));
    m.push(("poison", "glowstone_dust", "strong_poison"));
    start(&mut m, "ghast_tear", "regeneration");
    m.push(("regeneration", "redstone", "long_regeneration"));
    m.push(("regeneration", "glowstone_dust", "strong_regeneration"));
    start(&mut m, "blaze_powder", "strength");
    m.push(("strength", "redstone", "long_strength"));
    m.push(("strength", "glowstone_dust", "strong_strength"));
    m.push(("water", "fermented_spider_eye", "weakness"));
    m.push(("weakness", "redstone", "long_weakness"));
    start(&mut m, "phantom_membrane", "slow_falling");
    m.push(("slow_falling", "redstone", "long_slow_falling"));
    // Duplicates (water + X → mundane appears once per start mix) are kept once.
    let mut seen = std::collections::HashSet::new();
    m.retain(|e| seen.insert(*e));
    m
}

/// Every potion a mix produces or takes, so the container mixes can be listed per potion.
pub fn potions() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (a, _, b) in potion_mixes() {
        for p in [a, b] {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// One brewing recipe: `(input container, input potion, ingredient, output container, output potion)`.
pub type Brew = (&'static str, &'static str, &'static str, &'static str, &'static str);

/// Every vanilla brew: each potion mix in each of the three containers, then the container
/// mixes (gunpowder: potion → splash; dragon's breath: splash → lingering) for every potion.
pub fn all() -> Vec<Brew> {
    let mut out = Vec::new();
    for c in CONTAINERS {
        for (a, item, b) in potion_mixes() {
            out.push((c, a, item, c, b));
        }
    }
    for p in potions() {
        out.push((CONTAINERS[0], p, "gunpowder", CONTAINERS[1], p));
        out.push((CONTAINERS[1], p, "dragon_breath", CONTAINERS[2], p));
    }
    out
}

/// The SNBT the host's `item_from_snbt` reads for a bottle of `potion` (the game side now uses `subtypes`).
#[cfg_attr(not(test), allow(dead_code))]
pub fn potion_snbt(container: &str, potion: &str) -> String {
    format!(r#"{{id:"{container}",count:1,components:{{"minecraft:potion_contents":{{potion:"minecraft:{potion}"}}}}}}"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_has_vanilla_paths() {
        let m = potion_mixes();
        assert!(m.contains(&("water", "nether_wart", "awkward")));
        assert!(m.contains(&("awkward", "sugar", "swiftness")));
        assert!(m.contains(&("water", "sugar", "mundane")), "start mixes also make mundane");
        assert!(m.contains(&("strong_poison", "fermented_spider_eye", "strong_harming")));
        let mundane_from_sugar = m.iter().filter(|e| **e == ("water", "sugar", "mundane")).count();
        assert_eq!(mundane_from_sugar, 1);
        let all = all();
        assert!(all.contains(&("minecraft:potion", "swiftness", "gunpowder", "minecraft:splash_potion", "swiftness")));
        assert!(all.contains(&("minecraft:lingering_potion", "awkward", "sugar", "minecraft:lingering_potion", "swiftness")));
        assert_eq!(all.len(), m.len() * 3 + potions().len() * 2);
        assert_eq!(
            potion_snbt("minecraft:potion", "swiftness"),
            r#"{id:"minecraft:potion",count:1,components:{"minecraft:potion_contents":{potion:"minecraft:swiftness"}}}"#
        );
    }
}
