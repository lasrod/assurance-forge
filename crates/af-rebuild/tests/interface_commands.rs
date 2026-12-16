//! RB2: the rebuild issues only commands the interface issues. Each command
//! it lists is a `Session` command, called from `ui/src/core/` in both
//! shells: the browser's (`wasmCalls.ts`, a call of the core) and the
//! desktop's (`tauriCore.ts`, a Tauri command).

use std::path::PathBuf;

use af_session::Command;

fn read(path: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()))
}

#[test]
fn rb2_each_command_the_rebuild_issues_is_called_from_the_interface_core() {
    let wasm = read("ui/src/core/wasmCalls.ts");
    let tauri = read("ui/src/core/tauriCore.ts");
    let core = read("ui/src/core/Core.ts");
    let mut missing = Vec::new();
    for (kind, method, invoked) in af_rebuild::INTERFACE_COMMANDS {
        // A kind no command has is refused as an unknown variant; a real
        // one, asked with no fields, as missing them.
        let unknown = serde_json::from_value::<Command>(serde_json::json!({ "command": kind }))
            .err()
            .is_some_and(|error| error.to_string().contains("unknown variant"));
        if unknown {
            missing.push(format!("{kind}: no Session command is so named"));
        }
        if !core.contains(&format!("  {method}(")) {
            missing.push(format!("{kind}: Core.ts declares no {method}"));
        }
        if !wasm.contains(&format!("core.{method}(")) {
            missing.push(format!("{kind}: wasmCalls.ts never calls core.{method}"));
        }
        if !tauri.contains(&format!("('{invoked}'")) {
            missing.push(format!("{kind}: tauriCore.ts never invokes '{invoked}'"));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn rb2_the_plan_of_every_sample_issues_only_listed_commands() {
    let listed: Vec<&str> = af_rebuild::INTERFACE_COMMANDS
        .iter()
        .map(|(kind, _, _)| *kind)
        .collect();
    for sample in af_rebuild::SAMPLES {
        let document = af_rebuild::read(read(&format!("testdata/sacm/{sample}")).as_bytes())
            .unwrap_or_else(|error| panic!("{sample}: {error}"));
        for step in af_rebuild::plan(&document).steps {
            let kind = af_rebuild::command_kind(&step.command);
            assert!(listed.contains(&kind.as_str()), "{sample}: {kind}");
        }
    }
}
