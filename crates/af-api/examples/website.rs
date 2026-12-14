//! The website's files (X6 of `docs/roadmap/diagram-export.md`, DX19): the
//! website kit of each case named, made by the core as File ▸ Export ▸
//! Diagram for a Website… makes it, and written to `<out-dir>` as a site
//! serves them: the viewer and its style once, each case's data and faces,
//! and the faces' licence. The kit's preview, README, picture and Hugo
//! shortcode are for a person who downloads a kit, not for a site, and are
//! left out.
//!
//! ```text
//! cargo run -p af-api --example website -- <request.json> <fonts-dir> <out-dir> <case.sacm.xmi>...
//! ```
//!
//! It is the core's half of `ui/website/files.mjs`, the command, which
//! builds the viewer, takes the interface's English words and checks IBM
//! Plex by hash before it runs this; run that, not this. `<request.json>`
//! holds `words` and `viewer` as `PageExport` names them; `<fonts-dir>` the
//! five faces as `ui/website/plex.json` names them. Each case is drawn in
//! English with everything a reader of the kit can be shown: descriptions,
//! the glossary, the SACM details and, where the case has more than one
//! argument package, its modules.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use af_api::Core;
use af_api::contract::{
    ExportKit, ExportViewer, ExportWords, KitUnopened, OpenResult, PageExport, PageReading,
};
use af_export::kit;
use af_layout::{FaceName, Fonts, Style};
use serde::Deserialize;

/// What the command hands in: the interface's words and the viewer it built.
#[derive(Deserialize)]
struct Request {
    words: ExportWords,
    viewer: ExportViewer,
}

/// The faces' files, in the order `Fonts::new` takes them.
const FACES: [&str; 5] = [
    "IBMPlexSans-Regular.ttf",
    "IBMPlexSans-SemiBold.ttf",
    "IBMPlexSansJP-Regular.ttf",
    "IBMPlexSansJP-SemiBold.ttf",
    "IBMPlexMono-Regular.ttf",
];

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// Whether a file of a kit is one a site serves: the viewer, its style, a
/// case's data and faces, and the faces' licence.
fn served(name: &str, stem: &str) -> bool {
    name == kit::SCRIPT
        || name == kit::STYLE
        || name == kit::LICENCE
        || name == kit::data_file(stem)
        || FaceName::ALL
            .into_iter()
            .any(|face| name == kit::font_file(stem, face))
}

/// The files of the kit of the case at `path`.
fn kit_of(fonts: &Fonts, request: &Request, path: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let file = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("{}: no file name", path.display()))?;
    let mut core = Core::new(fonts.clone(), Style::default(), "en");
    if !matches!(core.open(&read(path)?), OpenResult::Opened { .. }) || !core.is_open() {
        return Err(format!("{file}: does not open"));
    }
    let modules = core
        .packages()
        .iter()
        .filter(|package| package.kind == "ArgumentPackage")
        .count();
    let asked = PageExport {
        file: file.to_owned(),
        words: request.words.clone(),
        viewer: request.viewer.clone(),
        reading: PageReading {
            descriptions: true,
            glossary: true,
            modules: modules > 1,
            sacm: true,
            // The site shows the argument, not its work in progress (DX16),
            // nor where its evidence is kept (DX15).
            evidence: false,
            problems: false,
            findings: false,
        },
        kit: Some(ExportKit {
            readme: String::new(),
            unopened: KitUnopened::default(),
        }),
    };
    let export = core
        .export_page(&asked)
        .map_err(|code| format!("{file}: {code}"))?;
    let af_export::Export::Kit { kit: made, .. } = export else {
        return Err(format!("{file}: not a kit"));
    };
    let files = kit::files(&made, &|face| core.font_bytes(face).unwrap_or_default())
        .map_err(|refusal| format!("{file}: {}", refusal.code()))?;
    Ok(files
        .into_iter()
        .filter(|(name, _)| served(name, &made.stem))
        .collect())
}

fn run(args: &[String]) -> Result<(), String> {
    let [request, fonts, out, cases @ ..] = args else {
        return Err(
            "usage: website <request.json> <fonts-dir> <out-dir> <case.sacm.xmi>...".to_owned(),
        );
    };
    if cases.is_empty() {
        return Err("no case named".to_owned());
    }
    let request: Request = serde_json::from_slice(&read(Path::new(request))?)
        .map_err(|error| format!("{request}: {error}"))?;
    let [a, b, c, d, e] = FACES.map(|face| read(&Path::new(fonts).join(face)));
    let fonts = Fonts::new(a?, b?, c?, d?, e?).map_err(|error| format!("{fonts}: {error:?}"))?;
    // Every kit holds the same viewer, style and licence: written once.
    let mut written: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for case in cases {
        for (name, bytes) in kit_of(&fonts, &request, Path::new(case))? {
            match written.get(&name) {
                Some(earlier) if *earlier != bytes => {
                    return Err(format!("{name}: two cases make it differently"));
                }
                Some(_) => {}
                None => {
                    written.insert(name, bytes);
                }
            }
        }
    }
    std::fs::create_dir_all(out).map_err(|error| format!("{out}: {error}"))?;
    for (name, bytes) in &written {
        let path = Path::new(out).join(name);
        std::fs::write(&path, bytes).map_err(|error| format!("{}: {error}", path.display()))?;
        println!("{} ({} bytes)", path.display(), bytes.len());
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("website: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Request, kit_of, served};
    use af_api::contract::{ExportViewer, ExportWords};
    use af_layout::Fonts;
    use std::path::{Path, PathBuf};

    fn testdata(path: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata")
            .join(path)
    }

    fn request() -> Request {
        let word = |text: &str| text.to_owned();
        Request {
            words: ExportWords {
                case_title: word("{case}"),
                module_title: word("{case}: {module}"),
                description: word("{goals} {strategies} {solutions} {undeveloped}"),
                unnamed_case: word("Unnamed case"),
                unnamed_module: word("Unnamed module"),
                case_architecture_title: word("{case}: architecture"),
                module_architecture_title: word("{case}: {module} architecture"),
                architecture_description: word("{modules} {contracts}"),
                notice: word("Drawn by {version}: {sans}, {sansJp}, {mono}."),
                fragment_title: word("{title} ({fragment})"),
                separator: word(", "),
            },
            viewer: ExportViewer {
                script: "export {};".to_owned(),
                style: ".afv{}".to_owned(),
            },
        }
    }

    /// The test faces: IBM's Sans and Mono, and a subset of its Sans JP.
    fn fonts() -> Fonts {
        let face =
            |file: &str| std::fs::read(testdata(&format!("fonts/{file}"))).unwrap_or_default();
        Fonts::new(
            face("IBMPlexSans-Regular.ttf"),
            face("IBMPlexSans-SemiBold.ttf"),
            face("AFTestSansJP-Regular.ttf"),
            face("AFTestSansJP-SemiBold.ttf"),
            face("IBMPlexMono-Regular.ttf"),
        )
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
    }

    #[test]
    fn a_site_is_given_the_viewer_its_style_the_licence_and_each_cases_data_and_faces() {
        let files = kit_of(
            &fonts(),
            &request(),
            &testdata("sacm/assurance-forge-example.sacm.xmi"),
        )
        .unwrap_or_else(|error| panic!("{error}"));
        let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "af-diagram-1.js",
                "af-diagram-1.css",
                "assurance-forge-example.diagram.json",
                "assurance-forge-example.sans.woff2",
                "assurance-forge-example.sans-semibold.woff2",
                "assurance-forge-example.mono.woff2",
                "OFL.txt",
            ]
        );
        let data = files
            .iter()
            .find(|(name, _)| name.ends_with(".diagram.json"))
            .map(|(_, bytes)| {
                serde_json::from_slice::<serde_json::Value>(bytes).unwrap_or_default()
            })
            .unwrap_or_default();
        // Everything a reader of the kit can be shown: the descriptions, the
        // glossary, the SACM details, and the example's modules.
        assert_eq!(data["format"], "af-diagram");
        assert_eq!(data["language"], "en");
        let nodes = data["nodes"].as_array().cloned().unwrap_or_default();
        assert!(
            nodes.iter().any(|node| node["statement"].is_string()),
            "descriptions"
        );
        assert!(
            nodes.iter().all(|node| node["sacm"]["class"].is_string()),
            "SACM details"
        );
        assert!(data.get("glossary").is_some(), "the glossary");
        // The whole case is the view shown; each of its two argument
        // packages is a view of its own beside it.
        assert_eq!(data["title"], "BrakingAssuranceCase");
        let modules: Vec<&str> = data["modules"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|view| view["module"]["identifier"].as_str())
            .collect();
        assert_eq!(modules, ["BrakingArgument", "FmeaConfidence"]);
    }

    #[test]
    fn a_kits_preview_readme_picture_and_shortcode_are_not_a_sites() {
        for name in [
            "af-diagram-1.js",
            "af-diagram-1.css",
            "OFL.txt",
            "brake.diagram.json",
            "brake.sans-jp.woff2",
        ] {
            assert!(served(name, "brake"), "{name}");
        }
        for name in [
            "index.html",
            "README.txt",
            "brake.svg",
            "layouts/shortcodes/af-diagram.html",
            "other.diagram.json",
            "other.sans.woff2",
        ] {
            assert!(!served(name, "brake"), "{name}");
        }
    }

    #[test]
    fn a_file_that_does_not_open_is_refused_with_its_name() {
        let missing = kit_of(
            &fonts(),
            &request(),
            &testdata("sacm/no-such-case.sacm.xmi"),
        );
        assert!(missing.is_err_and(|error| error.contains("no-such-case.sacm.xmi")));
        let readme = kit_of(&fonts(), &request(), &testdata("sacm/README.md"));
        assert_eq!(readme, Err("README.md: does not open".to_owned()));
    }
}
