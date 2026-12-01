//! The icon pack's tool (`tools/dev/icon-pack.ps1` runs `write_icon_pack`): reads every delivered
//! folder `private/probes/icon-pack/*/manifest.json` with its `icons/<id>/16.png` and `32.png`,
//! checks each entry (`bevel_core::icon_pack::check`; a bad entry is refused with a plain message
//! and left out), and writes the pictures as raw RGBA into `art/assets/icon-pack`, their art entries
//! `art/src/icon_pack.rs` and the table `core/src/icon_pack_table.rs`. Also the golden picture of
//! a pack icon on a task button and in a menu.

use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Icon};
use bevel_core::icon_pack;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// A PNG as straight-alpha pixels (`None`: missing or not readable).
fn read_png_icon(path: &Path) -> Option<Icon> {
    let decoder = png::Decoder::new(BufReader::new(File::open(path).ok()?));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width as i32, info.height as i32);
    let px = |k: usize| -> u32 {
        match info.color_type {
            png::ColorType::Rgba => u32::from(buf[k * 4 + 3]) << 24 | u32::from(buf[k * 4]) << 16 | u32::from(buf[k * 4 + 1]) << 8 | u32::from(buf[k * 4 + 2]),
            png::ColorType::Rgb => 0xFF00_0000 | u32::from(buf[k * 3]) << 16 | u32::from(buf[k * 3 + 1]) << 8 | u32::from(buf[k * 3 + 2]),
            _ => 0,
        }
    };
    if !matches!(info.color_type, png::ColorType::Rgba | png::ColorType::Rgb) || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    Some(Icon { width: w, height: h, pixels: (0..(w * h) as usize).map(px).collect() })
}

// ---- A small reader of the manifests' JSON (arrays, objects, strings, true/false/null, numbers).

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn str(&self) -> Option<&str> {
        if let Json::Str(s) = self { Some(s) } else { None }
    }
}

fn parse_json(text: &str) -> Result<Json, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    let v = value(&chars, &mut at)?;
    skip(&chars, &mut at);
    if at != chars.len() { Err("text after the JSON".into()) } else { Ok(v) }
}

fn skip(c: &[char], at: &mut usize) {
    while *at < c.len() && (c[*at].is_whitespace() || c[*at] == '\u{feff}') {
        *at += 1;
    }
}

fn value(c: &[char], at: &mut usize) -> Result<Json, String> {
    skip(c, at);
    match c.get(*at) {
        Some('[') => {
            *at += 1;
            let mut out = Vec::new();
            loop {
                skip(c, at);
                if c.get(*at) == Some(&']') {
                    *at += 1;
                    return Ok(Json::Arr(out));
                }
                out.push(value(c, at)?);
                skip(c, at);
                match c.get(*at) {
                    Some(',') => *at += 1,
                    Some(']') => {}
                    _ => return Err("an array without , or ]".into()),
                }
            }
        }
        Some('{') => {
            *at += 1;
            let mut out = Vec::new();
            loop {
                skip(c, at);
                if c.get(*at) == Some(&'}') {
                    *at += 1;
                    return Ok(Json::Obj(out));
                }
                let Json::Str(k) = value(c, at)? else { return Err("a key that is not a string".into()) };
                skip(c, at);
                if c.get(*at) != Some(&':') {
                    return Err("a key without :".into());
                }
                *at += 1;
                out.push((k, value(c, at)?));
                skip(c, at);
                match c.get(*at) {
                    Some(',') => *at += 1,
                    Some('}') => {}
                    _ => return Err("an object without , or }".into()),
                }
            }
        }
        Some('"') => {
            *at += 1;
            let mut s = String::new();
            while let Some(&ch) = c.get(*at) {
                *at += 1;
                match ch {
                    '"' => return Ok(Json::Str(s)),
                    '\\' => {
                        let e = *c.get(*at).ok_or("a string cut off")?;
                        *at += 1;
                        match e {
                            'n' => s.push('\n'),
                            't' => s.push('\t'),
                            'r' => s.push('\r'),
                            'b' | 'f' => {}
                            'u' => {
                                let hex: String = c.get(*at..*at + 4).ok_or("a \\u cut off")?.iter().collect();
                                *at += 4;
                                s.push(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).unwrap_or('\u{fffd}'));
                            }
                            other => s.push(other),
                        }
                    }
                    other => s.push(other),
                }
            }
            Err("a string without its end".into())
        }
        Some('t') if c[*at..].starts_with(&['t', 'r', 'u', 'e']) => {
            *at += 4;
            Ok(Json::Bool(true))
        }
        Some('f') if c[*at..].starts_with(&['f', 'a', 'l', 's', 'e']) => {
            *at += 5;
            Ok(Json::Bool(false))
        }
        Some('n') if c[*at..].starts_with(&['n', 'u', 'l', 'l']) => {
            *at += 4;
            Ok(Json::Null)
        }
        Some(ch) if *ch == '-' || ch.is_ascii_digit() => {
            let start = *at;
            while c.get(*at).is_some_and(|ch| *ch == '-' || *ch == '+' || *ch == '.' || *ch == 'e' || *ch == 'E' || ch.is_ascii_digit()) {
                *at += 1;
            }
            c[start..*at].iter().collect::<String>().parse().map(Json::Num).map_err(|_| "a bad number".into())
        }
        _ => Err("an unexpected character".into()),
    }
}

/// The lines "id = package name" of the store names list (comments after '#', blank lines skipped).
fn store_names(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter_map(|l| l.split_once('='))
        .map(|(id, name)| (id.trim().to_string(), name.trim().to_string()))
        .filter(|(id, name)| !id.is_empty() && !name.is_empty())
        .collect()
}

#[test]
fn the_store_names_list_is_read_as_written() {
    let text = "# a comment\nchatgpt = OpenAI.Codex  # the desktop app\n\n= nothing\nlonely =\n";
    assert_eq!(store_names(text), [("chatgpt".to_string(), "OpenAI.Codex".to_string())]);
}

/// One entry ready to be written.
struct Ready {
    id: String,
    name: String,
    exes: Vec<String>,
    store_name: Option<String>,
    icon16: Icon,
    icon32: Icon,
}

/// Reads and checks every delivered folder; the refusals in plain words.
fn delivered(root: &Path) -> (Vec<Ready>, Vec<String>) {
    let (mut ready, mut refused) = (Vec::<Ready>::new(), Vec::new());
    let mut folders: Vec<PathBuf> = fs::read_dir(root).map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.join("manifest.json").is_file()).collect()).unwrap_or_default();
    folders.sort();
    for folder in folders {
        let where_ = folder.file_name().unwrap().to_string_lossy().into_owned();
        let text = match fs::read_to_string(folder.join("manifest.json")) {
            Ok(t) => t,
            Err(e) => {
                refused.push(format!("{where_}: manifest.json cannot be read ({e})"));
                continue;
            }
        };
        let entries = match parse_json(&text) {
            Ok(Json::Arr(a)) => a,
            Ok(one @ Json::Obj(_)) => vec![one],
            Ok(_) => {
                refused.push(format!("{where_}: manifest.json is not a list of entries"));
                continue;
            }
            Err(e) => {
                refused.push(format!("{where_}: manifest.json is not valid JSON ({e})"));
                continue;
            }
        };
        for e in entries {
            let id = e.get("id").and_then(Json::str).unwrap_or("").to_string();
            let name = e.get("name").and_then(Json::str).unwrap_or("").trim().to_string();
            let exes: Vec<String> = match e.get("exe") {
                Some(Json::Arr(a)) => a.iter().map(|x| x.str().unwrap_or("").to_string()).collect(),
                Some(Json::Str(s)) => vec![s.clone()],
                _ => Vec::new(),
            };
            let store_name = e.get("store_name").and_then(Json::str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
            let icons = folder.join("icons").join(&id);
            let (i16, i32) = (read_png_icon(&icons.join("16.png")), read_png_icon(&icons.join("32.png")));
            let mut verdict = icon_pack::check(&id, &exes, i16.as_ref(), i32.as_ref());
            if verdict.is_ok() && name.is_empty() {
                verdict = Err(format!("{id}: no name"));
            }
            if verdict.is_ok() && ready.iter().any(|r| r.id == id) {
                verdict = Err(format!("{id}: the id is delivered twice"));
            }
            if let Some(e) = exes.iter().find(|e| ready.iter().any(|r| r.exes.contains(e))).filter(|_| verdict.is_ok()) {
                verdict = Err(format!("{id}: the program file {e} already belongs to another entry"));
            }
            match verdict {
                Ok(()) => ready.push(Ready { id, name, exes, store_name, icon16: i16.unwrap(), icon32: i32.unwrap() }),
                Err(why) => refused.push(format!("{where_}: refused: {why}")),
            }
        }
    }
    (ready, refused)
}

fn rgba(icon: &Icon) -> Vec<u8> {
    icon.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8]).collect()
}

/// Writes the pack from the delivered folders (run by `tools/dev/icon-pack.ps1`).
#[test]
#[ignore = "writes art/assets/icon-pack, art/src/icon_pack.rs and core/src/icon_pack_table.rs; run by tools/dev/icon-pack.ps1"]
fn write_icon_pack() {
    let root = repo();
    let source = std::env::var_os("BEVEL95_ICON_PACK").map(PathBuf::from).unwrap_or_else(|| root.join("private").join("probes").join("icon-pack"));
    let (mut ready, refused) = delivered(&source);
    for r in &refused {
        println!("REFUSED {r}");
    }
    // The tracked list of Store package names (`tools/dev/icon-pack-store-names.txt`, "id = package
    // name"): a delivery whose manifest left `store_name` empty gets it here, so no delivery is
    // edited by hand. A line for an id not delivered, or a name that is not a package name, is said.
    let names = fs::read_to_string(root.join("tools").join("dev").join("icon-pack-store-names.txt")).unwrap_or_default();
    for (id, name) in store_names(&names) {
        match ready.iter_mut().find(|r| r.id == id) {
            Some(r) if icon_pack::package_name(&format!("{name}_0000000000000!App")) == Some(name.as_str()) => {
                println!("store name {id}: {name}");
                r.store_name = Some(name);
            }
            Some(_) => println!("REFUSED store name {id}: {name:?} is not a package name"),
            None => println!("REFUSED store name {id}: no such entry delivered"),
        }
    }
    let assets = root.join("art").join("assets").join("icon-pack");
    fs::create_dir_all(&assets).unwrap();
    // Pictures of entries no longer delivered go.
    for e in fs::read_dir(&assets).unwrap().filter_map(|e| e.ok()) {
        let n = e.file_name().to_string_lossy().into_owned();
        if !ready.iter().any(|r| n == format!("{}-16.rgba", r.id) || n == format!("{}-32.rgba", r.id)) {
            fs::remove_file(e.path()).unwrap();
        }
    }
    let (mut art, mut table) = (String::new(), String::new());
    for r in &ready {
        for (size, icon) in [(16, &r.icon16), (32, &r.icon32)] {
            fs::write(assets.join(format!("{}-{size}.rgba", r.id)), rgba(icon)).unwrap();
            art.push_str(&format!("    pack(\"icon-pack/{0}-{size}\", include_bytes!(\"../assets/icon-pack/{0}-{size}.rgba\")),\n", r.id));
        }
        let exes = r.exes.iter().map(|e| format!("{e:?}")).collect::<Vec<_>>().join(", ");
        let store = r.store_name.as_ref().map_or("None".to_string(), |s| format!("Some({s:?})"));
        table.push_str(&format!(
            "    Packed {{\n        id: {:?},\n        name: {:?},\n        exes: &[{exes}],\n        store_name: {store},\n        icon16: crate::art::bytes(\"icon-pack/{}-16\", Look::Win98),\n        icon32: crate::art::bytes(\"icon-pack/{}-32\", Look::Win98),\n    }},\n",
            r.id, r.name, r.id, r.id
        ));
        println!("packed {} ({}): {}", r.id, r.name, r.exes.join(", "));
    }
    let art_file = format!(
        "//! The icon pack's pictures (`bevel_core::icon_pack`): hand-made Windows 98 style icons drawn for the\n//! owner, at 16x16 and 32x32, straight RGBA. Not Microsoft's and not the program makers' own files.\n//! Written by `tools/dev/icon-pack.ps1` (`core/tests/icon_pack.rs`); do not edit by hand.\n\nuse crate::{{Art, Depth, EVERY_LOOK, Entry}};\n\nconst fn pack(what: &'static str, bytes: &'static [u8]) -> Entry {{\n    Entry {{ what, looks: EVERY_LOOK, depth: Depth::TrueColor, art: Art::Bytes(bytes) }}\n}}\n\npub(crate) const ENTRIES: &[Entry] = &[\n{art}];\n"
    );
    let table_file = format!(
        "//! The icon pack's table (`icon_pack`). Written by `tools/dev/icon-pack.ps1`\n//! (`core/tests/icon_pack.rs`); do not edit by hand. An empty table switches the pack off.\n\n#[allow(unused_imports)]\nuse crate::art::Look;\nuse crate::icon_pack::Packed;\n\npub const PACK: &[Packed] = &[\n{table}];\n"
    );
    fs::write(root.join("art").join("src").join("icon_pack.rs"), art_file).unwrap();
    fs::write(root.join("core").join("src").join("icon_pack_table.rs"), table_file).unwrap();
    println!("{} entries packed, {} refused", ready.len(), refused.len());
}

/// The tool's checks on made-up deliveries: a good one, and one refused for each reason.
#[test]
fn the_tool_refuses_bad_deliveries() {
    let dir = std::env::temp_dir().join(format!("bevel95-icon-pack-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let write_png = |path: &Path, w: u32, h: u32, alpha: u8| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut enc = png::Encoder::new(File::create(path).unwrap(), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let data: Vec<u8> = (0..w * h).flat_map(|_| [200, 10, 10, alpha]).collect();
        enc.write_header().unwrap().write_image_data(&data).unwrap();
    };
    let deliver = |folder: &str, manifest: &str, id: &str, sizes: &[(u32, u8)]| {
        let f = dir.join(folder);
        fs::create_dir_all(&f).unwrap();
        fs::write(f.join("manifest.json"), manifest).unwrap();
        for (k, &(s, a)) in sizes.iter().enumerate() {
            write_png(&f.join("icons").join(id).join(if k == 0 { "16.png" } else { "32.png" }), s, s, a);
        }
    };
    deliver("a-good", r#"[{"id": "made-up", "name": "Made Up", "exe": ["madeup.exe"], "store_name": "", "sure": true}]"#, "made-up", &[(16, 255), (32, 255)]);
    deliver("b-id", r#"[{"id": "Made Up", "name": "x", "exe": ["x.exe"]}]"#, "Made Up", &[(16, 255), (32, 255)]);
    deliver("c-exe", r#"[{"id": "c", "name": "c", "exe": ["C:\\c.exe"]}]"#, "c", &[(16, 255), (32, 255)]);
    deliver("d-size", r#"[{"id": "d", "name": "d", "exe": ["d.exe"]}]"#, "d", &[(16, 255), (24, 255)]);
    deliver("e-alpha", r#"[{"id": "e", "name": "e", "exe": ["e.exe"]}]"#, "e", &[(16, 128), (32, 255)]);
    deliver("f-missing", r#"[{"id": "f", "name": "f", "exe": ["f.exe"]}]"#, "f", &[(16, 255)]);
    deliver("g-json", r#"[{"id": "g", "#, "g", &[(16, 255), (32, 255)]);
    deliver("h-twice", r#"[{"id": "h", "name": "h", "exe": ["madeup.exe"]}]"#, "h", &[(16, 255), (32, 255)]);
    let (ready, refused) = delivered(&dir);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(ready.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["made-up"]);
    assert_eq!(refused.len(), 7, "{refused:#?}");
    for (folder, word) in [("b-id", "id"), ("c-exe", "program file"), ("d-size", "32x32"), ("e-alpha", "half see-through"), ("f-missing", "missing"), ("g-json", "JSON"), ("h-twice", "already belongs")] {
        assert!(refused.iter().any(|r| r.starts_with(folder) && r.contains(word)), "{folder}: {refused:#?}");
    }
}

/// The delivered pack as built: every entry's pictures whole (16 and 32, alpha 0 or 255).
#[test]
fn the_built_pack_is_whole() {
    for p in icon_pack::pack() {
        let (a, b) = (icon_pack::picture(p, 16).expect("16"), icon_pack::picture(p, 32).expect("32"));
        assert_eq!(icon_pack::check(p.id, &p.exes.iter().map(|e| e.to_string()).collect::<Vec<_>>(), Some(&a), Some(&b)), Ok(()));
    }
    let _ = Framebuffer::new(1, 1, 0);
}
