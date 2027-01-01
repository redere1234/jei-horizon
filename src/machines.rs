//! Hub: the recipes of Create's machines (`create:*` recipe types, from any mod that ships
//! them). The game hands a mod's own recipe type over as its JSON file, so the parsing is here,
//! with no game calls: what goes in and out, the chances and the notes; `index` resolves names.

use mod_api::serde_json::Value;

use crate::recipes::{Category, Deco, Layout, Shape, SlotPos, fmt_num};

/// The machine recipe types, in tab order.
#[cfg_attr(not(test), allow(dead_code))]
pub const TYPES: &[&str] = &[
    "create:mechanical_crafting",
    "create:pressing",
    "create:mixing",
    "create:compacting",
    "create:deploying",
    "create:cutting",
    "create:crushing",
    "create:milling",
    "create:splashing",
    "create:haunting",
    "create:filling",
    "create:emptying",
    "create:item_application",
    "create:sandpaper_polishing",
    "create:sequenced_assembly",
];

/// A machine category: inputs in a grid on the left, an arrow, outputs (with their chances)
/// on the right, lines of text below.
pub struct Machine {
    uid: &'static str,
    title: &'static str,
    icon: &'static str,
    catalysts: &'static [&'static str],
    in_cols: usize,
    out_cols: usize,
    /// Rows of slots.
    rows: usize,
    /// Lines of text under the slots.
    lines: usize,
    /// Outputs come with a chance each: room for it right of the slot.
    chances: bool,
    /// The category is at least this wide (for its lines).
    min_w: f32,
}

const ARROW: f32 = 30.0;

pub const MACHINES: [Machine; 15] = [
    Machine { uid: "create:mechanical_crafting", title: "jei_horizon.create.mechanical_crafting", icon: "create:mechanical_crafter", catalysts: &["create:mechanical_crafter"], in_cols: 5, out_cols: 1, rows: 5, lines: 0, chances: false, min_w: 0.0 },
    Machine { uid: "create:pressing", title: "jei_horizon.create.pressing", icon: "create:mechanical_press", catalysts: &["create:mechanical_press"], in_cols: 1, out_cols: 2, rows: 1, lines: 0, chances: true, min_w: 0.0 },
    Machine { uid: "create:mixing", title: "jei_horizon.create.mixing", icon: "create:mechanical_mixer", catalysts: &["create:mechanical_mixer", "create:basin"], in_cols: 3, out_cols: 1, rows: 3, lines: 4, chances: true, min_w: 160.0 },
    Machine { uid: "create:compacting", title: "jei_horizon.create.compacting", icon: "create:basin", catalysts: &["create:mechanical_press", "create:basin"], in_cols: 3, out_cols: 1, rows: 4, lines: 2, chances: true, min_w: 160.0 },
    Machine { uid: "create:deploying", title: "jei_horizon.create.deploying", icon: "create:deployer", catalysts: &["create:deployer"], in_cols: 2, out_cols: 1, rows: 1, lines: 1, chances: true, min_w: 160.0 },
    Machine { uid: "create:cutting", title: "jei_horizon.create.cutting", icon: "create:mechanical_saw", catalysts: &["create:mechanical_saw"], in_cols: 1, out_cols: 2, rows: 1, lines: 0, chances: true, min_w: 0.0 },
    Machine { uid: "create:crushing", title: "jei_horizon.create.crushing", icon: "create:crushing_wheel", catalysts: &["create:crushing_wheel"], in_cols: 1, out_cols: 2, rows: 3, lines: 0, chances: true, min_w: 0.0 },
    Machine { uid: "create:milling", title: "jei_horizon.create.milling", icon: "create:millstone", catalysts: &["create:millstone"], in_cols: 1, out_cols: 2, rows: 2, lines: 0, chances: true, min_w: 0.0 },
    Machine { uid: "create:splashing", title: "jei_horizon.create.splashing", icon: "minecraft:water_bucket", catalysts: &["create:encased_fan"], in_cols: 1, out_cols: 2, rows: 1, lines: 1, chances: true, min_w: 160.0 },
    Machine { uid: "create:haunting", title: "jei_horizon.create.haunting", icon: "minecraft:soul_campfire", catalysts: &["create:encased_fan"], in_cols: 1, out_cols: 2, rows: 1, lines: 1, chances: true, min_w: 160.0 },
    Machine { uid: "create:filling", title: "jei_horizon.create.filling", icon: "create:spout", catalysts: &["create:spout"], in_cols: 2, out_cols: 1, rows: 1, lines: 1, chances: true, min_w: 160.0 },
    Machine { uid: "create:emptying", title: "jei_horizon.create.emptying", icon: "create:item_drain", catalysts: &["create:item_drain"], in_cols: 1, out_cols: 2, rows: 1, lines: 1, chances: true, min_w: 160.0 },
    Machine { uid: "create:item_application", title: "jei_horizon.create.item_application", icon: "create:andesite_casing", catalysts: &[], in_cols: 2, out_cols: 1, rows: 1, lines: 1, chances: true, min_w: 160.0 },
    Machine { uid: "create:sandpaper_polishing", title: "jei_horizon.create.sandpaper_polishing", icon: "create:sand_paper", catalysts: &["create:sand_paper", "create:red_sand_paper"], in_cols: 1, out_cols: 1, rows: 1, lines: 0, chances: true, min_w: 0.0 },
    Machine { uid: "create:sequenced_assembly", title: "jei_horizon.create.sequenced_assembly", icon: "create:precision_mechanism", catalysts: &[], in_cols: 2, out_cols: 2, rows: 5, lines: 3, chances: true, min_w: 160.0 },
];

impl Machine {
    fn out_pitch(&self) -> f32 {
        if self.chances { 48.0 } else { 18.0 }
    }
    fn slots_h(&self) -> f32 {
        self.rows as f32 * 18.0
    }
}

impl Category for Machine {
    fn uid(&self) -> &'static str {
        self.uid
    }
    fn title_key(&self) -> &'static str {
        self.title
    }
    fn icon(&self) -> &'static str {
        self.icon
    }
    fn catalysts(&self) -> &'static [&'static str] {
        self.catalysts
    }
    fn size(&self) -> (f32, f32) {
        let w = self.in_cols as f32 * 18.0 + ARROW + self.out_cols as f32 * self.out_pitch();
        let text = if self.lines > 0 { 4.0 + self.lines as f32 * 10.0 } else { 0.0 };
        (w.max(self.min_w), self.slots_h() + text)
    }
    /// Slots past the category's room are left out. The crafter's grid keeps its cells; the
    /// other machines' few slots are centred beside the arrow.
    fn layout(&self, shape: &Shape) -> Layout {
        let grid = |n: usize, cols: usize, x0: f32, pitch: f32| -> Vec<SlotPos> {
            let n = n.min(cols * self.rows);
            let y0 = ((self.rows - n.div_ceil(cols).min(self.rows)) as f32 * 9.0).floor();
            (0..n).map(|i| SlotPos { x: x0 + (i % cols) as f32 * pitch, y: y0 + (i / cols) as f32 * 18.0, big: false }).collect()
        };
        let out_x = self.in_cols as f32 * 18.0 + ARROW;
        let inputs = grid(shape.inputs, self.in_cols, 0.0, 18.0);
        let outputs = grid(shape.outputs, self.out_cols, out_x, self.out_pitch());
        let mut decos = vec![Deco::Arrow { x: self.in_cols as f32 * 18.0 + 4.0, y: ((self.slots_h() - 16.0) / 2.0).floor(), progress_ticks: None }];
        for (pos, chance) in outputs.iter().zip(&shape.chances) {
            if let Some(c) = chance {
                decos.push(Deco::Label { x: pos.x + 20.0, y: pos.y + 5.0, key: "jei_horizon.create.chance", args: vec![fmt_num(*c)], right: false });
            }
        }
        for (i, (key, args)) in shape.lines.iter().take(self.lines).enumerate() {
            decos.push(Deco::Label { x: 0.0, y: self.slots_h() + 4.0 + i as f32 * 10.0, key, args: args.clone(), right: false });
        }
        Layout { inputs, outputs, decos }
    }
}

// ---------------------------------------------------------------- reading the files

/// A result: the item, how many, and its chance in percent when it is not certain.
#[derive(Clone, Debug, PartialEq)]
pub struct Out {
    pub id: String,
    pub count: u32,
    pub chance: Option<f32>,
}

/// A fluid in millibuckets, by id, or by `#tag`.
#[derive(Clone, Debug, PartialEq)]
pub struct Fluid {
    pub id: String,
    pub amount: u32,
    /// The potion a bottle's worth of it holds (`minecraft:night_vision`).
    pub potion: Option<String>,
}

/// Heat a basin needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heat {
    None,
    Heated,
    Superheated,
}

/// A machine recipe as its file says it.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    /// Each input slot's ingredient, as `Host::recipe_ingredient` reads it (None: an empty cell).
    pub inputs: Vec<Option<Value>>,
    pub outputs: Vec<Out>,
    pub fluids_in: Vec<Fluid>,
    pub fluids_out: Vec<Fluid>,
    pub heat: Heat,
    /// The second item is a tool the machine keeps.
    pub keeps_tool: bool,
    /// Sequenced assembly: the steps' recipe types in order, equal neighbours counted together.
    pub steps: Vec<(String, u32)>,
    pub loops: u32,
}

/// An ingredient as the older files write it (`{"item": …}`, `{"tag": …}`, a list) in the form
/// the game reads (`"x"`, `"#x"`).
fn ingredient(v: &Value) -> Value {
    match v {
        Value::Object(o) if o.get("type").is_none_or(|t| t.as_str().is_some_and(|t| t.ends_with(":tag"))) => {
            if let Some(Value::String(t)) = o.get("tag") {
                Value::String(format!("#{}", t.trim_start_matches('#')))
            } else if let Some(Value::String(i)) = o.get("item") {
                Value::String(i.clone())
            } else {
                v.clone()
            }
        }
        Value::Array(a) => Value::Array(a.iter().map(ingredient).collect()),
        _ => v.clone(),
    }
}

fn is_fluid(v: &Value) -> bool {
    v.get("amount").is_some()
}

fn fluid(v: &Value) -> Option<Fluid> {
    let amount = v.get("amount")?.as_u64()? as u32;
    let first = |k: &str| match v.get(k) {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Array(a)) => a.first().and_then(Value::as_str).map(str::to_string),
        _ => None,
    };
    let id = first("fluid").or_else(|| first("id")).or_else(|| first("fluids")).or_else(|| first("tag").map(|t| format!("#{}", t.trim_start_matches('#'))))?;
    let potion = v.get("components").and_then(|c| c.get("minecraft:potion_contents")).and_then(|p| p.as_str().or_else(|| p.get("potion")?.as_str())).map(str::to_string);
    Some(Fluid { id, amount, potion })
}

fn results(v: &Value) -> Vec<&Value> {
    match (v.get("results"), v.get("result")) {
        (Some(Value::Array(a)), _) => a.iter().collect(),
        (_, Some(r)) => vec![r],
        _ => vec![],
    }
}

fn out(v: &Value) -> Option<Out> {
    if let Value::String(id) = v {
        return Some(Out { id: id.clone(), count: 1, chance: None });
    }
    let id = v.get("id").or_else(|| v.get("item"))?.as_str()?.to_string();
    let count = v.get("count").and_then(Value::as_u64).unwrap_or(1).max(1) as u32;
    let chance = v.get("chance").and_then(Value::as_f64).filter(|c| *c < 1.0).map(|c| c as f32 * 100.0);
    Some(Out { id, count, chance })
}

/// Reads one recipe file of type `kind`; None when it shows nothing.
pub fn parse(kind: &str, json: &Value) -> Option<Parsed> {
    let mut p = Parsed { inputs: vec![], outputs: vec![], fluids_in: vec![], fluids_out: vec![], heat: Heat::None, keeps_tool: false, steps: vec![], loops: 1 };
    for r in results(json) {
        if is_fluid(r) {
            p.fluids_out.extend(fluid(r));
        } else {
            p.outputs.extend(out(r));
        }
    }
    match kind {
        "create:mechanical_crafting" => {
            let rows: Vec<Vec<char>> = json.get("pattern")?.as_array()?.iter().filter_map(|r| r.as_str().map(|s| s.chars().collect())).collect();
            let key = json.get("key")?;
            // Centred on the 5x5 grid; a larger pattern (a mod's own) shows its first five.
            let w = rows.iter().map(Vec::len).max().unwrap_or(0).min(5);
            let h = rows.len().min(5);
            let (dx, dy) = ((5 - w) / 2, (5 - h) / 2);
            p.inputs = vec![None; 25];
            for (y, row) in rows.iter().take(5).enumerate() {
                for (x, c) in row.iter().take(5).enumerate() {
                    if let Some(v) = key.get(c.to_string()) {
                        p.inputs[(y + dy) * 5 + x + dx] = Some(ingredient(v));
                    }
                }
            }
        }
        "create:sequenced_assembly" => {
            p.inputs.push(Some(ingredient(json.get("ingredient")?)));
            p.loops = json.get("loops").and_then(Value::as_u64).unwrap_or(1) as u32;
            for step in json.get("sequence")?.as_array()? {
                // A step's first item is the half-made piece; the rest is what it adds.
                let ins = step.get("ingredients").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
                for v in ins.iter().skip(1) {
                    if is_fluid(v) {
                        p.fluids_in.extend(fluid(v));
                    } else {
                        p.inputs.push(Some(ingredient(v)));
                    }
                }
                let t = step.get("type").and_then(Value::as_str).unwrap_or_default().to_string();
                match p.steps.last_mut() {
                    Some((last, n)) if *last == t => *n += 1,
                    _ => p.steps.push((t, 1)),
                }
            }
            // Here the chances are weights of one draw (a missing one is 1).
            let weight = |r: &Value| r.get("chance").and_then(Value::as_f64).unwrap_or(1.0);
            let items: Vec<&Value> = results(json).into_iter().filter(|r| !is_fluid(r) && out(r).is_some()).collect();
            let sum: f64 = items.iter().map(|r| weight(r)).sum();
            for (o, r) in p.outputs.iter_mut().zip(&items) {
                o.chance = (items.len() > 1 && sum > 0.0).then(|| (weight(r) / sum * 1000.0).round() as f32 / 10.0);
            }
        }
        _ => {
            for v in json.get("ingredients")?.as_array()? {
                if is_fluid(v) {
                    p.fluids_in.extend(fluid(v));
                } else {
                    p.inputs.push(Some(ingredient(v)));
                }
            }
        }
    }
    p.heat = match json.get("heat_requirement").and_then(Value::as_str) {
        Some("heated") => Heat::Heated,
        Some("superheated") => Heat::Superheated,
        _ => Heat::None,
    };
    p.keeps_tool = json.get("keep_held_item").and_then(Value::as_bool).unwrap_or(false);
    let empty = p.outputs.is_empty() && p.fluids_out.is_empty();
    (!empty).then_some(p)
}

/// The buckets a fluid may come in, best first.
pub fn buckets(fluid: &str) -> Vec<String> {
    match fluid.strip_prefix('#') {
        Some(t) => {
            let path = t.rsplit([':', '/']).next().unwrap_or(t);
            vec![format!("minecraft:{path}_bucket"), format!("create:{path}_bucket")]
        }
        None => vec![format!("{fluid}_bucket")],
    }
}

/// The translation keys a fluid's name may have, best first.
pub fn fluid_keys(fluid: &str) -> Vec<String> {
    let of = |ns: &str, path: &str| {
        let path = path.replace('/', ".");
        vec![format!("fluid.{ns}.{path}"), format!("fluid_type.{ns}.{path}"), format!("block.{ns}.{path}")]
    };
    match fluid.strip_prefix('#') {
        Some(t) => {
            let path = t.rsplit([':', '/']).next().unwrap_or(t);
            let mut v = of("create", path);
            v.extend(of("minecraft", path));
            v.push(format!("jei_horizon.fluid.{path}"));
            v
        }
        None => {
            let (ns, path) = fluid.split_once(':').unwrap_or(("minecraft", fluid));
            let mut v = of(ns, path);
            v.push(format!("jei_horizon.fluid.{path}"));
            v
        }
    }
}

/// The block tag a `neoforge:block_tag` ingredient names.
pub fn block_tag(v: &Value) -> Option<&str> {
    (v.get("type")?.as_str()? == "neoforge:block_tag").then(|| v.get("tag")?.as_str()).flatten()
}

/// A readable name out of an id, for a fluid with no translation.
pub fn plain_name(id: &str) -> String {
    let path = id.rsplit([':', '/']).next().unwrap_or(id).replace('_', " ");
    let mut c = path.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// The title's key of a machine recipe type (a step's name).
pub fn title_of(kind: &str) -> Option<&'static str> {
    MACHINES.iter().find(|m| m.uid == kind).map(|m| m.title)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::serde_json::json;

    #[test]
    fn odd_files_never_panic() {
        // 0.5.5: another mod's file of a Create type can be anything; parsing never panics.
        let odd = [
            json!(null),
            json!([]),
            json!({"results": 5}),
            json!({"results": [{"id": 7}], "ingredients": "x"}),
            json!({"results": [{"amount": -1, "fluid": "a:b"}], "ingredients": [{"amount": "lots"}]}),
            json!({"result": {"id": "a:x"}, "pattern": ["ABCDEFG", "", "A"], "key": {"A": {"item": "a:y"}}}),
            json!({"result": {"id": "a:x"}, "pattern": ["AAAAAAAAA", "AAAAAAAAA", "AAAAAAAAA", "AAAAAAAAA", "AAAAAAAAA", "AAAAAAAAA", "AAAAAAAAA"], "key": {"A": "a:y"}}),
            json!({"results": [{"id": "a:x", "chance": 9.0}], "ingredient": {"tag": "#c:x"}, "sequence": [{}, {"type": 3}], "loops": -2}),
        ];
        for kind in TYPES {
            for v in &odd {
                let _ = parse(kind, v);
            }
        }
        assert!(parse("create:pressing", &json!({"results": [{"id": "a:x", "count": 0}], "ingredients": [{"item": "a:y"}]})).is_some_and(|p| p.outputs[0].count == 1));
    }

    #[test]
    fn categories_and_types_match() {
        assert_eq!(MACHINES.iter().map(|m| m.uid).collect::<Vec<_>>(), TYPES);
    }

    #[test]
    fn reads_chances_counts_and_older_ingredients() {
        let p = parse("create:crushing", &json!({"ingredients": [{"tag": "c:ores/iron"}], "results": [{"id": "a:b"}, {"id": "a:b", "count": 2, "chance": 0.75}]})).unwrap();
        assert_eq!(p.inputs, vec![Some(json!("#c:ores/iron"))]);
        assert_eq!(p.outputs[0], Out { id: "a:b".into(), count: 1, chance: None });
        assert_eq!(p.outputs[1], Out { id: "a:b".into(), count: 2, chance: Some(75.0) });
    }

    #[test]
    fn splits_fluids_from_items_and_reads_heat() {
        let p = parse(
            "create:mixing",
            &json!({"heat_requirement": "heated", "ingredients": [{"item": "minecraft:sugar"}, {"type": "neoforge:tag", "amount": 250, "tag": "c:milk"}], "results": [{"amount": 250, "id": "create:chocolate"}]}),
        )
        .unwrap();
        assert_eq!(p.inputs, vec![Some(json!("minecraft:sugar"))]);
        assert_eq!(p.fluids_in, vec![Fluid { id: "#c:milk".into(), amount: 250, potion: None }]);
        assert_eq!(p.fluids_out, vec![Fluid { id: "create:chocolate".into(), amount: 250, potion: None }]);
        assert_eq!(p.heat, Heat::Heated);
        assert_eq!(buckets("#c:milk")[0], "minecraft:milk_bucket");
    }

    #[test]
    fn reads_potions_and_block_tags() {
        let p = parse(
            "create:filling",
            &json!({"ingredients": [{"type": "neoforge:block_tag", "tag": "a:mud"}, {"type": "neoforge:components", "amount": 25, "fluids": "create:potion", "components": {"minecraft:potion_contents": {"potion": "minecraft:night_vision"}}}], "results": [{"id": "a:b"}]}),
        )
        .unwrap();
        assert_eq!(p.fluids_in, vec![Fluid { id: "create:potion".into(), amount: 25, potion: Some("minecraft:night_vision".into()) }]);
        assert_eq!(p.inputs[0].as_ref().and_then(block_tag), Some("a:mud"));
    }

    #[test]
    fn reads_a_sequence_with_weights() {
        let p = parse(
            "create:sequenced_assembly",
            &json!({"ingredient": {"tag": "c:plates/gold"}, "results": [{"chance": 3.0, "id": "a:x"}, {"id": "a:y"}],
                "sequence": [
                    {"type": "create:deploying", "ingredients": [{"item": "a:half"}, [{"tag": "c:nuggets/iron"}, {"tag": "c:nuggets/zinc"}]]},
                    {"type": "create:deploying", "ingredients": [{"item": "a:half"}, {"item": "a:cog"}]},
                    {"type": "create:pressing", "ingredients": [{"item": "a:half"}]}]}),
        )
        .unwrap();
        assert_eq!(p.inputs, vec![Some(json!("#c:plates/gold")), Some(json!(["#c:nuggets/iron", "#c:nuggets/zinc"])), Some(json!("a:cog"))]);
        assert_eq!(p.steps, vec![("create:deploying".into(), 2), ("create:pressing".into(), 1)]);
        assert_eq!(p.outputs.iter().map(|o| o.chance).collect::<Vec<_>>(), vec![Some(75.0), Some(25.0)]);
        assert_eq!(p.loops, 1);
    }

    #[test]
    fn centres_a_small_pattern_on_the_crafters_grid() {
        let p = parse("create:mechanical_crafting", &json!({"pattern": ["A"], "key": {"A": {"item": "a:b"}}, "result": {"id": "a:c", "count": 2}})).unwrap();
        assert_eq!(p.inputs.iter().position(Option::is_some), Some(12));
        assert_eq!(p.outputs[0].count, 2);
    }

    /// Every recipe file under `CREATE_RECIPES` (Create's `data/create/recipe`) reads, and
    /// fits its category's slots and lines. Skipped without that variable.
    #[test]
    fn reads_every_create_recipe() {
        let Ok(root) = std::env::var("CREATE_RECIPES") else { return };
        let mut dirs = vec![std::path::PathBuf::from(root)];
        let (mut n, mut bad) = (0, Vec::new());
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    dirs.push(p);
                    continue;
                }
                let v: Value = mod_api::serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
                let kind = v["type"].as_str().unwrap_or_default().to_string();
                if !kind.starts_with("create:") {
                    continue;
                }
                n += 1;
                let Some(m) = MACHINES.iter().find(|m| m.uid == kind) else {
                    bad.push(format!("{kind}: no category"));
                    continue;
                };
                let Some(r) = parse(&kind, &v) else {
                    bad.push(format!("{}: unread", p.display()));
                    continue;
                };
                // Fluids take a slot too (their bucket).
                let ins = r.inputs.len() + r.fluids_in.len();
                let outs = r.outputs.len() + r.fluids_out.len();
                let own = usize::from(matches!(m.uid, "create:splashing" | "create:haunting" | "create:item_application"));
                let lines = own + r.fluids_in.len() + r.fluids_out.len() + usize::from(r.heat != Heat::None) + usize::from(r.keeps_tool) + if r.steps.is_empty() { 0 } else { 2 };
                if ins > m.in_cols * m.rows || outs > m.out_cols * m.rows || lines > m.lines {
                    bad.push(format!("{}: {ins} in, {outs} out, {lines} lines", p.display()));
                }
            }
        }
        assert!(n > 500, "only {n} recipes");
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
