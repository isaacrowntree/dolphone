//! The docs' tables of devices and modems, made from the device profiles phoned
//! ships and from docs/data/modems.toml (phone_core::generated).

use phone_core::generated::{cell, check};
use serde::Deserialize;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

#[test]
fn the_device_table_is_current() {
    let mut out = "| Device | Status | Front ends | What works |\n|---|---|---|---|\n".to_string();
    let mut profiles = crate::devices::built_in();
    // The Flipper One first, the generic profile last, the rest by name.
    profiles.sort_by_key(|p| (p.id != "flipper-one", p.id == "generic", p.name.clone()));
    for p in profiles {
        out += &format!(
            "| {} | {} | {} | {} |\n",
            cell(&p.name),
            cell(&p.status),
            p.front_ends.join(", "),
            cell(&p.summary)
        );
    }
    check("docs/HARDWARE.md", "devices", &out);
}

#[derive(Deserialize)]
struct Modems {
    modem: Vec<Modem>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Modem {
    group: String,
    name: String,
    form: String,
    #[serde(rename = "for")]
    for_: String,
    calls: String,
    audio: String,
    telstra: String,
    catch: String,
    sources: Vec<(String, String)>,
}

#[test]
fn the_modem_tables_are_current() {
    let text = std::fs::read_to_string(format!("{ROOT}/docs/data/modems.toml")).unwrap();
    let modems: Modems = toml::from_str(&text).unwrap();
    let links = |m: &Modem| m.sources.iter().map(|(l, u)| format!("[{}]({u})", cell(l))).collect::<Vec<_>>().join(", ");
    let group = |g: &'static str| modems.modem.iter().filter(move |m| m.group == g);
    let mut out = String::new();
    out += "### In the slot as it is\n\n| For | Modem | Calls | Call audio | Telstra | Catch | Sources |\n|---|---|---|---|---|---|---|\n";
    for m in group("fits") {
        out += &format!(
            "| {} | **{}** ({}) | {} | {} | {} | {} | {} |\n",
            cell(&m.for_),
            cell(&m.name),
            cell(&m.form),
            cell(&m.calls),
            cell(&m.audio),
            cell(&m.telstra),
            cell(&m.catch),
            links(m)
        );
    }
    out += "\n### With an adapter, or unconfirmed\n\n| Modem | Calls | Call audio | Telstra | Catch | Sources |\n|---|---|---|---|---|---|\n";
    for m in group("adapter").chain(group("unconfirmed")) {
        let name = if m.form.is_empty() { cell(&m.name) } else { format!("{} ({})", cell(&m.name), cell(&m.form)) };
        out += &format!(
            "| {name} | {} | {} | {} | {} | {} |\n",
            cell(&m.calls),
            cell(&m.audio),
            cell(&m.telstra),
            cell(&m.catch),
            links(m)
        );
    }
    out += "\n### Not for calls\n\nBy their makers' or certifiers' accounts:\n\n";
    for m in group("no-calls") {
        let catch = if m.catch.is_empty() { String::new() } else { format!(": {}", m.catch) };
        out += &format!("- {}{catch} ({})\n", m.name, links(m));
    }
    assert!(modems.modem.iter().all(|m| ["fits", "adapter", "unconfirmed", "no-calls"].contains(&m.group.as_str())));
    check("docs/HARDWARE.md", "modems", &out);
}
