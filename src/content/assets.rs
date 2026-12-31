//! Offline checks use the same local files that Bevy and include_bytes consume.
use super::*;
use std::path::Path;

pub(super) fn check(root: &Path, book: &Book) -> Result<(), String> {
    let stone = &book.stone;
    use crate::intent::Actor;
    for (rig, actor) in [
        (&stone.actor, Actor::Leonie),
        (&stone.companion, Actor::Ina),
    ] {
        model(
            root,
            &rig.model,
            &rig.joint,
            Some(crate::actors::clip_names(actor)),
        )
        .map_err(|e| format!("{SHARED} [Heartstone] {e}"))?;
    }
    model(root, "garten/Apfelgarten.glb", "Apfelholz", None)
        .map_err(|e| format!("{HOME} [Garden] {e}"))?;
    for name in [
        "sounds/Wave1.ogg",
        "sounds/Wave2.ogg",
        "sounds/BigWave.ogg",
        "sounds/Charge.ogg",
        &stone.lines[0].voice,
    ] {
        let path = root.join(name);
        let bytes = std::fs::read(path).map_err(|e| format!("{SHARED} [Heartstone] {name} {e}"))?;
        if !bytes.starts_with(b"OggS") {
            return Err(format!("{SHARED} [Heartstone] invalid audio {name}"));
        }
    }
    Ok(())
}

fn model(root: &Path, name: &str, node: &str, clips: Option<&[&str]>) -> Result<(), String> {
    let bytes = std::fs::read(root.join(name)).map_err(|e| format!("{name} {e}"))?;
    let json = glb(&bytes).ok_or_else(|| format!("invalid GLB {name}"))?;
    if !json["nodes"]
        .as_array()
        .is_some_and(|nodes| nodes.iter().filter(|n| n["name"] == node).count() == 1)
    {
        return Err(format!("{name} missing or ambiguous anchor {node}"));
    }
    if let Some(expected) = clips {
        let actual = json["animations"]
            .as_array()
            .ok_or_else(|| format!("{name} missing clips {expected:?}"))?;
        if actual.len() != expected.len()
            || !actual
                .iter()
                .zip(expected)
                .all(|(clip, id)| clip["name"].as_str() == Some(*id))
        {
            return Err(format!("{name} expected ordered clips {expected:?}"));
        }
    }
    Ok(())
}

fn glb(bytes: &[u8]) -> Option<serde_json::Value> {
    let word = |i| Some(u32::from_le_bytes(bytes.get(i..i + 4)?.try_into().ok()?) as usize);
    if !bytes.starts_with(b"glTF")
        || word(4)? != 2
        || word(8)? != bytes.len()
        || bytes.get(16..20)? != b"JSON"
    {
        return None;
    }
    serde_json::from_slice(bytes.get(20..20usize.checked_add(word(12)?)?)?).ok()
}

#[test]
fn rejects_truncated_model() {
    assert!(glb(b"glTF").is_none());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    assert!(
        model(&root, "leonie/Leonie.glb", "Grip.R", Some(&["Missing"]))
            .unwrap_err()
            .contains("Missing")
    );
}
