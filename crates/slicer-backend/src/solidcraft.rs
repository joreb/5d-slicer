// SPDX-License-Identifier: Apache-2.0
//! Reading the open design through SolidCraft's commands (`document.inspect`, `model.mesh`).
//!
//! The functions take the command runner as a closure, so the plugins pass
//! `craft::plugin::commands::run` and the tests pass a fake.

use crate::MeshSource;
use serde_json::{Value, json};

/// A command runner: command id and JSON arguments in, JSON reply or the failure text out.
pub type RunCommand<'a> = &'a dyn Fn(&str, &str) -> Result<String, String>;

#[derive(Debug, thiserror::Error)]
pub enum CollectError {
    #[error("the model has no visible solid bodies")]
    NoBodies,
    #[error("no visible body is named `{0}`")]
    NoSuchBody(String),
    #[error("{command}: {reason}")]
    Command { command: String, reason: String },
    #[error("{0}: the reply is not what SolidCraft documents ({1})")]
    Reply(&'static str, String),
}

fn run_json(run: RunCommand<'_>, command: &str, args: &Value) -> Result<Value, CollectError> {
    let text = run(command, &args.to_string()).map_err(|reason| CollectError::Command { command: command.to_owned(), reason })?;
    serde_json::from_str(&text).map_err(|e| CollectError::Reply(leak(command), e.to_string()))
}

/// The command names are a handful of literals; this keeps the error type `'static`.
fn leak(command: &str) -> &'static str {
    match command {
        "document.inspect" => "document.inspect",
        "model.mesh" => "model.mesh",
        _ => "command",
    }
}

/// The names of the visible bodies, in the model's order.
pub fn visible_bodies(run: RunCommand<'_>) -> Result<Vec<String>, CollectError> {
    let reply = run_json(run, "document.inspect", &json!({"bodies": true, "timeline": false}))?;
    let list = reply.get("bodies").and_then(Value::as_array).ok_or_else(|| CollectError::Reply("document.inspect", "no `bodies` list".to_owned()))?;
    Ok(list
        .iter()
        .filter(|b| b.get("visible").and_then(Value::as_bool).unwrap_or(true) && b.get("removed_later").and_then(Value::as_bool) != Some(true))
        .filter_map(|b| b.get("name").and_then(Value::as_str).map(str::to_owned))
        .collect())
}

/// One body's mesh from `model.mesh`, in millimeters.
pub fn body_mesh(run: RunCommand<'_>, body: &str, tolerance: f64) -> Result<MeshSource, CollectError> {
    let reply = run_json(run, "model.mesh", &json!({"body": body, "tolerance": tolerance}))?;
    let bad = |what: &str| CollectError::Reply("model.mesh", what.to_owned());
    let positions = reply
        .get("positions")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("no `positions`"))?
        .iter()
        .map(|p| {
            let c = p.as_array().filter(|c| c.len() == 3)?;
            // f32 is plenty for a printed part, and it is what the slicer holds.
            Some([c[0].as_f64()? as f32, c[1].as_f64()? as f32, c[2].as_f64()? as f32])
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| bad("a position is not three numbers"))?;
    let triangles = reply
        .get("triangles")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("no `triangles`"))?
        .iter()
        .map(|t| {
            let c = t.as_array().filter(|c| c.len() == 3)?;
            let idx = |v: &Value| u32::try_from(v.as_u64()?).ok();
            Some([idx(&c[0])?, idx(&c[1])?, idx(&c[2])?])
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| bad("a triangle is not three corner numbers"))?;
    Ok(MeshSource::Indexed { name: body.to_owned(), positions, triangles })
}

/// The meshes of every visible body (or of the one named), as the slicer takes them.
pub fn collect_meshes(run: RunCommand<'_>, tolerance: f64, only: Option<&str>) -> Result<Vec<MeshSource>, CollectError> {
    let mut names = visible_bodies(run)?;
    if let Some(only) = only.filter(|s| !s.trim().is_empty()) {
        if !names.iter().any(|n| n == only) {
            return Err(CollectError::NoSuchBody(only.to_owned()));
        }
        names.retain(|n| n == only);
    }
    if names.is_empty() {
        return Err(CollectError::NoBodies);
    }
    names.iter().map(|n| body_mesh(run, n, tolerance)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(command: &str, args: &str) -> Result<String, String> {
        let args: Value = serde_json::from_str(args).map_err(|e| e.to_string())?;
        match command {
            "document.inspect" => Ok(json!({"bodies": [
                {"name": "Block", "feature": 1, "visible": true},
                {"name": "Hidden", "feature": 2, "visible": false},
                {"name": "Gone", "feature": 3, "visible": true, "removed_later": true}
            ]})
            .to_string()),
            "model.mesh" if args["body"] == "Block" => Ok(json!({
                "body": "Block", "component": 0, "frame": "component-local-mm",
                "positions": [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                "triangles": [[0, 1, 2]]
            })
            .to_string()),
            "model.mesh" => Err("no such body".to_owned()),
            other => Err(format!("unexpected {other}")),
        }
    }

    #[test]
    fn only_visible_bodies_are_collected() {
        assert_eq!(visible_bodies(&fake).unwrap(), vec!["Block".to_owned()]);
        let meshes = collect_meshes(&fake, 0.05, None).unwrap();
        assert_eq!(meshes.len(), 1);
        match &meshes[0] {
            MeshSource::Indexed { name, positions, triangles } => {
                assert_eq!((name.as_str(), positions.len(), triangles.len()), ("Block", 3, 1));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_missing_body_is_named() {
        assert!(matches!(collect_meshes(&fake, 0.05, Some("Nope")), Err(CollectError::NoSuchBody(_))));
        assert!(matches!(collect_meshes(&fake, 0.05, Some("Hidden")), Err(CollectError::NoSuchBody(_))));
        assert_eq!(collect_meshes(&fake, 0.05, Some("Block")).unwrap().len(), 1);
    }

    #[test]
    fn an_empty_design_is_unsupported_not_a_crash() {
        let empty = |_: &str, _: &str| Ok(json!({"bodies": []}).to_string());
        assert!(matches!(collect_meshes(&empty, 0.05, None), Err(CollectError::NoBodies)));
        let garbage = |_: &str, _: &str| Ok("[1]".to_owned());
        assert!(matches!(collect_meshes(&garbage, 0.05, None), Err(CollectError::Reply(..))));
    }
}
