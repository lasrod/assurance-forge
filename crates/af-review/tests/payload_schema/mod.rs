//! SCCG's published payload schema (D6 of `docs/roadmap/sccg-0.12.md`, lane
//! L2b of #1397): each data package of a packet is checked against
//! `dist/data_package_payloads.schema.json` at `definitions/<id>`, the
//! type and shape contract 4.0.0 gives every field.
//!
//! The schema is read from the SCCG submodule and checked with `boon`, a
//! dev-dependency only: no build of Forge but its tests holds a schema
//! checker.

use std::path::PathBuf;

use af_review::Packet;
use af_sccg::Catalogue;
use boon::{Compiler, Draft, SchemaIndex, Schemas};
use serde_json::Value;

/// Where the schema is put in the compiler: read from the submodule, never
/// fetched.
const AT: &str = "file:///sccg/dist/data_package_payloads.schema.json";

pub struct Payloads {
    schemas: Schemas,
    /// Each package's schema, by its id.
    packages: Vec<(String, SchemaIndex)>,
}

impl Payloads {
    /// The schema of every package the published file defines (an upper
    /// case id; the rest are its item types), which must be of `catalogue`'s
    /// SCCG and contract versions.
    pub fn published(catalogue: &Catalogue) -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../external/safety-case-core-guidelines/dist/data_package_payloads.schema.json",
        );
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "{}: {error} (run `git submodule update --init external/safety-case-core-guidelines`)",
                path.display()
            )
        });
        let document: Value = serde_json::from_str(&text)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let ids: Vec<String> = document["definitions"]
            .as_object()
            .into_iter()
            .flat_map(|definitions| definitions.keys())
            .filter(|id| id.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
            .cloned()
            .collect();
        let text_of = |key: &str| document[key].as_str().unwrap_or_default().to_owned();
        assert_eq!(
            (text_of("sccg_version"), text_of("schema_version")),
            (
                catalogue.sccg_version.clone(),
                catalogue.schema_version.clone()
            ),
            "the payload schema is the built-in catalogue's"
        );
        let mut compiler = Compiler::new();
        compiler.set_default_draft(Draft::V7);
        compiler
            .add_resource(AT, document)
            .unwrap_or_else(|error| panic!("{error:#}"));
        let mut schemas = Schemas::new();
        let packages = ids
            .into_iter()
            .map(|id| {
                let index = compiler
                    .compile(&format!("{AT}#/definitions/{id}"), &mut schemas)
                    .unwrap_or_else(|error| panic!("{id}: {error:#}"));
                (id, index)
            })
            .collect();
        Self { schemas, packages }
    }

    /// What is wrong with `packet`'s packages by the schema, each naming
    /// the node, the package and where: a package the schema does not
    /// define, or `data` its definition refuses. A package not implemented
    /// sends no `data`, so there is nothing to check.
    pub fn problems(&self, packet: &Packet) -> Vec<String> {
        let node = &packet.element.element_id;
        let mut wrong = Vec::new();
        for package in &packet.data_packages {
            let Some(data) = &package.data else {
                continue;
            };
            let Some((_, index)) = self.packages.iter().find(|(id, _)| *id == package.id) else {
                wrong.push(format!(
                    "{node} {}: no such package in the schema",
                    package.id
                ));
                continue;
            };
            let value = Value::Object(data.clone());
            if let Err(error) = self.schemas.validate(&value, *index) {
                wrong.push(format!("{node} {}: {error}", package.id));
            }
        }
        wrong
    }
}
