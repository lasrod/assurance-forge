//! File ▸ Export ▸ Diagram as SVG… (X1 of `docs/roadmap/diagram-export.md`):
//! the diagram shown or every module, named after the case's file, with the
//! page's words, and refused while there is nothing to draw or a proposal is
//! shown; and File ▸ Export ▸ Interactive Diagram… (X3), the diagram shown as
//! one HTML page, with what readers can see (X4), or as the website kit
//! (X5).

use af_api::Core;
use af_api::contract::{
    EditResult, ExportCut, ExportKit, ExportScope, ExportSplit, ExportTheme, ExportViewer,
    ExportWords, KitUnopened, PageExport, PageReading, SvgExport,
};
use af_layout::{Fonts, Style};

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn fonts() -> Fonts {
    Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

fn opened(sample: &str) -> Core {
    let mut core = Core::new(fonts(), Style::default(), "en");
    core.open(&testdata(&format!("sacm/{sample}")));
    assert!(core.is_open(), "setup: {sample} opens");
    core
}

fn request(scope: ExportScope, theme: ExportTheme, file: &str) -> SvgExport {
    SvgExport {
        scope,
        theme,
        file: file.to_owned(),
        words: ExportWords {
            case_title: "Case {case}".to_owned(),
            module_title: "Module {module} of {case}".to_owned(),
            description: "{goals} goals, {strategies} strategies, {solutions} solutions, {undeveloped} undeveloped".to_owned(),
            unnamed_case: "Unnamed case".to_owned(),
            unnamed_module: "Unnamed module".to_owned(),
            case_architecture_title: "Architecture of {case}".to_owned(),
            module_architecture_title: "Architecture of {module} of {case}".to_owned(),
            architecture_description: "{modules} modules, {contracts} contracts".to_owned(),
            notice: "Drawn by {version}: {sans}, {sansJp}, {mono}.".to_owned(),
            fragment_title: "{title}, part {fragment}".to_owned(),
            separator: " + ".to_owned(),
        },
        split: None,
    }
}

/// The diagram shown split at `cuts`, each fragment named `Part <n>`.
fn split_request(cuts: &[&str]) -> SvgExport {
    SvgExport {
        split: Some(ExportSplit {
            first: "Part 1".to_owned(),
            cuts: cuts
                .iter()
                .enumerate()
                .map(|(n, node)| ExportCut {
                    node: (*node).to_owned(),
                    name: format!("Part {}", n + 2),
                })
                .collect(),
        }),
        ..request(ExportScope::Shown, ExportTheme::Light, "brakes.sacm.xmi")
    }
}

/// A file an export makes, its faces embedded as the shells embed them.
struct Packed {
    name: String,
    bytes: Vec<u8>,
}

/// `core`'s export of `request`, packed with the faces it was handed.
fn packed(core: &mut Core, request: &SvgExport) -> Result<Packed, &'static str> {
    let export = core.export_svg(request)?;
    let bytes = af_export::pack(&export, |face| core.font_bytes(face).unwrap_or_default())
        .map_err(af_export::Refusal::code)?;
    Ok(Packed {
        name: export.name().to_owned(),
        bytes,
    })
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap_or_else(|error| panic!("UTF-8: {error}"))
}

/// The text of the first `<tag ...>…</tag>` of `svg`.
fn first<'a>(svg: &'a str, tag: &str) -> &'a str {
    let open = svg
        .find(&format!("<{tag}"))
        .unwrap_or_else(|| panic!("no <{tag}>"));
    let start = open + svg[open..].find('>').unwrap_or(0) + 1;
    let end = start + svg[start..].find(&format!("</{tag}>")).unwrap_or(0);
    &svg[start..end]
}

/// The names and bytes of a stored `.zip`, read by its central directory.
fn entries(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
    let u16_at = |at: usize| usize::from(u16::from_le_bytes([zip[at], zip[at + 1]]));
    let u32_at =
        |at: usize| u32::from_le_bytes([zip[at], zip[at + 1], zip[at + 2], zip[at + 3]]) as usize;
    let end = zip.len() - 22;
    assert_eq!(u32_at(end), 0x0605_4b50, "the end of the central directory");
    let mut at = u32_at(end + 16);
    let mut out = Vec::new();
    for _ in 0..u16_at(end + 10) {
        assert_eq!(u32_at(at), 0x0201_4b50);
        let size = u32_at(at + 24);
        let name_length = u16_at(at + 28);
        let header = u32_at(at + 42);
        let name =
            String::from_utf8(zip[at + 46..at + 46 + name_length].to_vec()).unwrap_or_default();
        let data = header + 30 + u16_at(header + 26) + u16_at(header + 28);
        out.push((name, zip[data..data + size].to_vec()));
        at += 46 + name_length;
    }
    out
}

#[test]
fn the_diagram_shown_is_one_svg_named_after_the_case_file() {
    let mut core = opened("sacm_example_core_argument.sacm.xmi");
    let revision = core.revision();
    let exported = packed(
        &mut core,
        &request(ExportScope::Shown, ExportTheme::Light, "brakes.sacm.xmi"),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(exported.name, "brakes.svg");
    let svg = text(&exported.bytes);
    assert!(svg.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg "));
    let diagram = core.diagram().unwrap_or_else(|| panic!("a diagram"));
    for node in &diagram.diagram.nodes {
        let id = format!("id=\"af-{}\"", node.id);
        assert_eq!(svg.matches(&id).count(), 1, "{id} once");
    }
    // Its words, filled by the core.
    assert!(
        first(svg, "title").starts_with("Case "),
        "{}",
        first(svg, "title")
    );
    assert_eq!(
        first(svg, "desc"),
        "3 goals, 1 strategies, 2 solutions, 1 undeveloped"
    );
    assert!(svg.contains(" lang=\"en\""));
    // The page's notice, filled, then the faces' licence as written.
    let metadata = first(svg, "metadata");
    assert!(
        metadata.starts_with(&format!(
            "Drawn by {}: AF Export Sans, AF Export Sans JP, AF Export Mono.",
            env!("CARGO_PKG_VERSION")
        )),
        "{metadata}"
    );
    assert!(metadata.contains("SIL Open Font License"));
    // Nothing of the case changed.
    assert_eq!(core.revision(), revision);
}

#[test]
fn dark_differs_from_light_only_in_its_colours() {
    let mut core = opened("sacm_example_core_argument.sacm.xmi");
    let light = packed(
        &mut core,
        &request(ExportScope::Shown, ExportTheme::Light, "a.sacm.xmi"),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let dark = packed(
        &mut core,
        &request(ExportScope::Shown, ExportTheme::Dark, "a.sacm.xmi"),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_ne!(light.bytes, dark.bytes);
    let without_style = |svg: &str| {
        let start = svg.find("<style>").unwrap_or(0);
        let end = svg.find("</style>").unwrap_or(0);
        format!("{}{}", &svg[..start], &svg[end..])
    };
    assert_eq!(
        without_style(text(&light.bytes)),
        without_style(text(&dark.bytes))
    );
    assert!(text(&dark.bytes).contains("#0a0d12"), "the dark ground");
}

#[test]
fn the_package_shown_is_the_diagram_exported() {
    let mut core = opened("modular.sacm.xmi");
    assert!(core.show_package(Some("pkg_braking")));
    let exported = packed(
        &mut core,
        &request(ExportScope::Shown, ExportTheme::Light, "modular.sacm.xmi"),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let svg = text(&exported.bytes);
    assert_eq!(
        first(svg, "title"),
        "Module Braking of VehicleAssuranceCase"
    );
    assert!(svg.contains("id=\"af-BG1\""));
    assert!(
        !svg.contains("id=\"af-G1\""),
        "the vehicle's goal is not in Braking"
    );
}

#[test]
fn every_module_is_a_file_of_its_own_in_one_zip() {
    let mut core = opened("modular.sacm.xmi");
    let exported = packed(
        &mut core,
        &request(ExportScope::Modules, ExportTheme::Light, "modular.sacm.xmi"),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(exported.name, "modular.zip");
    let files = entries(&exported.bytes);
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["Vehicle.svg", "Braking.svg"]);
    for (name, bytes) in &files {
        let module = name.trim_end_matches(".svg");
        let svg = text(bytes);
        assert_eq!(
            first(svg, "title"),
            format!("Module {module} of VehicleAssuranceCase")
        );
        assert!(svg.trim_end().ends_with("</svg>"), "{name} whole");
    }
    assert!(text(&files[0].1).contains("id=\"af-G1\""));
    assert!(text(&files[1].1).contains("id=\"af-BG1\""));
    assert!(!text(&files[1].1).contains("id=\"af-G1\""));
}

#[test]
fn term_underlines_are_drawn_as_the_canvas_draws_them() {
    let mut core = opened("terms.sacm.xmi");
    let marked = core
        .diagram()
        .unwrap_or_else(|| panic!("a diagram"))
        .diagram
        .nodes
        .iter()
        .map(|node| node.terms.len())
        .sum::<usize>();
    assert!(marked > 0, "setup: terms marked on the canvas");
    let exported = packed(
        &mut core,
        &request(ExportScope::Shown, ExportTheme::Light, "terms.sacm.xmi"),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let svg = text(&exported.bytes);
    assert_eq!(
        svg.matches("class=\"af-underline af-term\"").count(),
        marked
    );
}

#[test]
fn an_export_is_refused_with_nothing_to_draw_or_a_proposal_shown() {
    let words = request(ExportScope::Shown, ExportTheme::Light, "a.sacm.xmi");
    let mut nothing = Core::new(fonts(), Style::default(), "en");
    assert_eq!(nothing.export_svg(&words), Err("AF-EXPORT-001"));
    let mut no_fonts = Core::without_fonts(Style::default(), "en");
    no_fonts.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    assert_eq!(no_fonts.export_svg(&words), Err("AF-EXPORT-001"));

    let mut core = opened("sacm_example_core_argument.sacm.xmi");
    let modules = request(ExportScope::Modules, ExportTheme::Light, "a.sacm.xmi");
    core.start_proposal(None, None, 1.0);
    assert_eq!(core.export_svg(&words), Err("AF-EXPORT-002"));
    assert_eq!(core.export_svg(&modules), Err("AF-EXPORT-002"));
    core.close_proposal(2.0);
    assert!(core.export_svg(&words).is_ok());

    // A case with no argument package has no module to draw.
    let mut none = Core::new(fonts(), Style::default(), "en");
    none.open(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="empty">
  <name content="Empty" />
</sacm:AssuranceCasePackage>
"#,
    );
    assert!(none.is_open(), "setup: the empty case opens");
    assert_eq!(none.export_svg(&modules), Err("AF-EXPORT-004"));
    assert!(
        none.export_svg(&words).is_ok(),
        "its diagram, empty, is drawn"
    );
}

#[test]
fn the_browsers_export_packed_apart_is_the_desktops() {
    // The browser's core draws the files; its export module, loaded on the
    // first export, packs what crosses to it as JSON with the faces the core
    // was handed (DX3). The bytes are the desktop's, packed as drawn.
    for (sample, scope) in [
        ("modular.sacm.xmi", ExportScope::Shown),
        ("modular.sacm.xmi", ExportScope::Modules),
        ("gallery-japanese.sacm.xmi", ExportScope::Shown),
    ] {
        let mut core = opened(sample);
        let asked = request(scope, ExportTheme::Dark, sample);
        let desktop = packed(&mut core, &asked).unwrap_or_else(|code| panic!("{sample}: {code}"));
        let unpacked = core
            .export_svg(&asked)
            .unwrap_or_else(|code| panic!("{sample}: {code}"));
        let json = serde_json::to_string(&unpacked).unwrap_or_default();
        assert!(!json.contains("@font-face"), "{sample}: no faces cross");
        let crossed: af_export::Export =
            serde_json::from_str(&json).unwrap_or_else(|error| panic!("{sample}: {error}"));
        let bytes = af_export::pack(&crossed, |face| core.font_bytes(face).unwrap_or_default())
            .unwrap_or_else(|refusal| panic!("{sample}: {refusal:?}"));
        assert_eq!(crossed.name(), desktop.name, "{sample}");
        assert!(bytes == desktop.bytes, "{sample} {scope:?}: the same bytes");
        let files = if desktop.name.ends_with(".zip") {
            entries(&bytes).into_iter().map(|(_, svg)| svg).collect()
        } else {
            vec![bytes]
        };
        for svg in &files {
            assert!(text(svg).contains("@font-face"), "{sample}: faces embedded");
        }
    }
}

#[test]
fn a_module_named_with_nothing_a_file_name_keeps_is_named_in_the_pages_word() {
    let mut core = opened("modular.sacm.xmi");
    let modules: Vec<String> = core
        .packages()
        .into_iter()
        .filter(|package| package.kind == "ArgumentPackage")
        .map(|package| package.id)
        .collect();
    for (id, name) in modules.iter().zip([" / ", "?"]) {
        assert!(
            !matches!(
                core.rename_module(id, name),
                af_api::contract::EditResult::Refused { .. }
            ),
            "setup: {id} renamed"
        );
    }
    let mut asked = request(ExportScope::Modules, ExportTheme::Light, "modular.sacm.xmi");
    // The page's word, cleaned as a module's own name is.
    asked.words.unnamed_module = "Module: unnamed/".to_owned();
    let exported = packed(&mut core, &asked).unwrap_or_else(|code| panic!("{code}"));
    let names: Vec<String> = entries(&exported.bytes)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["Module unnamed.svg", "Module unnamed (2).svg"]);
}

#[test]
fn x2_a_split_is_a_zip_of_a_file_for_each_fragment_joined_by_the_off_diagram_decorator() {
    // The welcome page's example: G1 supported by G2, G3 and G4.
    let mut core = opened("assurance-forge-example.sacm.xmi");
    let revision = core.revision();
    let exported =
        packed(&mut core, &split_request(&["G2", "G3"])).unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(exported.name, "brakes.zip");
    let files = entries(&exported.bytes);
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["brakes-1.svg", "brakes-2.svg", "brakes-3.svg"]);
    let svgs: Vec<&str> = files.iter().map(|(_, bytes)| text(bytes)).collect();
    for (n, svg) in svgs.iter().enumerate() {
        assert!(svg.starts_with(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<svg "
        ));
        assert!(
            first(svg, "title").ends_with(&format!(", part Part {}", n + 1)),
            "{}",
            first(svg, "title")
        );
        // Its faces embedded, as every export's.
        assert!(
            svg.contains("@font-face{font-family:'AF Export Sans'"),
            "{n}"
        );
    }
    // The top of the argument in the first, G2 and G3 repeated at its
    // bottom, each pointing at the fragment it continues in; each at the
    // top of its own, pointing back.
    let triangles = |svg: &str| svg.matches("class=\"af-off-diagram\"").count();
    assert_eq!(triangles(svgs[0]), 2);
    assert!(svgs[0].contains(">Part 2</text>") && svgs[0].contains(">Part 3</text>"));
    for svg in &svgs[1..] {
        assert_eq!(triangles(svg), 1);
        assert!(svg.contains(">Part 1</text>"));
    }
    assert!(svgs[0].contains("id=\"af-G1\"") && !svgs[1].contains("id=\"af-G1\""));
    assert!(svgs[1].contains("id=\"af-Sn1\"") && !svgs[0].contains("id=\"af-Sn1\""));
    assert_eq!(core.revision(), revision);

    // In the order the cuts are given, numbered so.
    let exported =
        packed(&mut core, &split_request(&["G3", "G2"])).unwrap_or_else(|code| panic!("{code}"));
    let files = entries(&exported.bytes);
    assert!(text(&files[1].1).contains("id=\"af-Sn3\""));

    // No cut: one file in the .zip, the diagram shown, without a decorator.
    let exported = packed(&mut core, &split_request(&[])).unwrap_or_else(|code| panic!("{code}"));
    let files = entries(&exported.bytes);
    assert_eq!(files.len(), 1);
    assert_eq!(triangles(text(&files[0].1)), 0);
}

#[test]
fn x2_a_split_is_refused_at_a_node_it_cannot_be_cut_at_and_of_every_module() {
    let mut core = opened("assurance-forge-example.sacm.xmi");
    // The top goal, a solution, a context, a node that is not there.
    for node in ["G1", "Sn1", "C1", "nothing"] {
        assert_eq!(
            core.export_svg(&split_request(&[node])),
            Err("AF-EXPORT-009"),
            "{node}"
        );
    }
    let mut modules = split_request(&["G2"]);
    modules.scope = ExportScope::Modules;
    let mut modular = opened("modular.sacm.xmi");
    assert_eq!(modular.export_svg(&modules), Err("AF-EXPORT-010"));
}

#[test]
fn x2_the_dialog_is_offered_every_node_the_split_takes_and_no_other() {
    // The whole case of the example, a module shown, and a loop of support.
    for (sample, package) in [
        ("assurance-forge-example.sacm.xmi", None),
        ("modular.sacm.xmi", Some("pkg_braking")),
        ("gallery-roots-and-cycle.sacm.xmi", None),
    ] {
        let mut core = opened(sample);
        assert!(core.show_package(package));
        let offer = core
            .export_split_offer("Brakes  v2.sacm.xmi")
            .expect("open");
        assert_eq!(offer.stem, af_export::case_stem("Brakes  v2.sacm.xmi"));
        assert!(!offer.cuts.is_empty(), "setup: {sample}");
        let diagram = core.diagram().expect("open").diagram;
        let goals_and_strategies: Vec<String> = diagram
            .nodes
            .iter()
            .filter(|node| {
                matches!(
                    node.kind,
                    af_api::contract::NodeKind::Goal | af_api::contract::NodeKind::Strategy
                )
            })
            .map(|node| node.id.clone())
            .collect();
        for node in &goals_and_strategies {
            let taken = core.export_svg(&split_request(&[node])).is_ok();
            assert_eq!(taken, offer.cuts.contains(node), "{sample}: {node}");
        }
    }
    let none = Core::new(fonts(), Style::default(), "en");
    assert_eq!(none.export_split_offer("brakes.sacm.xmi"), None);
}

/// File ▸ Export ▸ Interactive Diagram… with a stand-in viewer (X3).
fn page_request(file: &str, script: &str) -> PageExport {
    PageExport {
        file: file.to_owned(),
        words: request(ExportScope::Shown, ExportTheme::Light, file).words,
        viewer: ExportViewer {
            script: script.to_owned(),
            style: ".afv-stage{cursor:grab}".to_owned(),
        },
        reading: PageReading {
            descriptions: true,
            ..PageReading::default()
        },
        kit: None,
    }
}

/// #1235: an export of a case made with New Case is titled by the name the
/// case is then given, and names its modules with it (DX4).
#[test]
fn issue_1235_an_export_is_titled_by_the_name_the_case_is_given() {
    let mut core = Core::new(fonts(), Style::default(), "en");
    core.new_case("New assurance case", "Main argument");
    let case = core.packages()[0].id.clone();
    let mut titled = |title: &str| {
        let svg = packed(
            &mut core,
            &request(ExportScope::Shown, ExportTheme::Light, "new.sacm"),
        )
        .unwrap_or_else(|code| panic!("{code}"));
        assert_eq!(first(text(&svg.bytes), "title"), title);
        let page = core
            .export_page(&page_request("new.sacm", "void 0;"))
            .unwrap_or_else(|code| panic!("{code}"));
        let page = af_export::pack(&page, |face| core.font_bytes(face).unwrap_or_default())
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        let titled = format!("<title>{title}</title>");
        assert!(text(&page).contains(&titled), "{titled}");
        let revision = core.revision();
        core.set_case_name(&case, "Enterprise trust", Some("en"), revision)
    };
    assert!(matches!(
        titled("Case New assurance case"),
        EditResult::Applied { .. }
    ));
    assert!(matches!(
        titled("Case Enterprise trust"),
        EditResult::Unchanged
    ));
}

#[test]
fn x3_the_interactive_page_of_the_diagram_shown_is_named_after_the_case() {
    let mut core = opened("modular.sacm.xmi");
    let asked = page_request("modular.sacm.xmi", "void 0;");
    let export = core
        .export_page(&asked)
        .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(export.name(), "modular.html");
    // It crosses to the browser's export module as JSON, without its faces,
    // and packs there to the desktop's bytes (DX3).
    let json = serde_json::to_string(&export).unwrap_or_default();
    assert!(!json.contains("@font-face"), "no faces cross");
    let crossed: af_export::Export =
        serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    let bytes = af_export::pack(&crossed, |face| core.font_bytes(face).unwrap_or_default())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let desktop = af_export::pack(&export, |face| core.font_bytes(face).unwrap_or_default())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(bytes == desktop, "the same bytes");
    let html = text(&bytes);
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("<title>Case VehicleAssuranceCase</title>"));
    assert!(html.contains("@font-face"), "faces embedded");
    assert!(
        html.contains("<script>void 0;</script>"),
        "the viewer handed in"
    );
    // The package shown is the diagram exported, titled as the SVG's is.
    let braking = core
        .packages()
        .into_iter()
        .find(|package| package.name.as_deref() == Some("Braking"))
        .unwrap_or_else(|| panic!("setup: Braking"));
    assert!(core.show_package(Some(&braking.id)));
    let module = core
        .export_page(&asked)
        .unwrap_or_else(|code| panic!("{code}"));
    let module = af_export::pack(&module, |face| core.font_bytes(face).unwrap_or_default())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(text(&module).contains("<title>Module Braking of VehicleAssuranceCase</title>"));
}

#[test]
fn x3_the_interactive_page_is_refused_as_an_svg_is_and_for_a_viewer_it_cannot_hold() {
    let asked = page_request("a.sacm.xmi", "void 0;");
    let mut nothing = Core::new(fonts(), Style::default(), "en");
    assert_eq!(nothing.export_page(&asked).err(), Some("AF-EXPORT-001"));
    let mut core = opened("sacm_example_core_argument.sacm.xmi");
    core.start_proposal(None, None, 1.0);
    assert_eq!(core.export_page(&asked).err(), Some("AF-EXPORT-002"));
    core.close_proposal(2.0);
    assert!(core.export_page(&asked).is_ok());
    assert_eq!(
        core.export_page(&page_request("a.sacm.xmi", "x='</script>'"))
            .err(),
        Some("AF-EXPORT-011")
    );
}

/// The data of the page `core` makes for `reading`, read back from its
/// block.
fn page_data(core: &mut Core, reading: PageReading) -> serde_json::Value {
    let mut asked = page_request("case.sacm.xmi", "void 0;");
    asked.reading = reading;
    let export = core
        .export_page(&asked)
        .unwrap_or_else(|code| panic!("{code}"));
    let bytes = af_export::pack(&export, |face| core.font_bytes(face).unwrap_or_default())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let html = text(&bytes);
    let open = "<script type=\"application/json\" id=\"af-data\">";
    let start = html.find(open).unwrap_or_else(|| panic!("a data block")) + open.len();
    let end = start + html[start..].find("</script>").unwrap_or(0);
    serde_json::from_str(&html[start..end]).unwrap_or_else(|error| panic!("{error}"))
}

/// The node of `data` whose SACM id is `id`.
fn named<'a>(data: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
    data["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["id"] == id)
        .unwrap_or_else(|| panic!("{id}"))
}

fn node<'a>(data: &'a serde_json::Value, identifier: &str) -> &'a serde_json::Value {
    data["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["identifier"] == identifier)
        .unwrap_or_else(|| panic!("{identifier}"))
}

#[test]
fn x4_what_the_dialog_chooses_is_what_the_data_carries() {
    let mut core = opened("terms.sacm.xmi");
    let none = page_data(&mut core, PageReading::default());
    assert!(none.get("glossary").is_none() && none.get("modules").is_none());
    for key in ["statement", "terms", "sacm", "opens"] {
        assert!(
            none["nodes"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|node| node.get(key).is_none()),
            "no {key}"
        );
    }
    let all = page_data(
        &mut core,
        PageReading {
            descriptions: true,
            glossary: true,
            modules: true,
            sacm: true,
            ..PageReading::default()
        },
    );
    // The descriptions, in the interface's language.
    let g1 = node(&all, "G1");
    assert_eq!(
        g1["statement"],
        "This safety case shows the system is acceptably safe in its ODD, whatever the ODDS of failure."
    );
    // The glossary lists the terms the diagram uses, in its order, and no
    // other: "safety" is only ever inside "safety case".
    let listed: Vec<&str> = all["glossary"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|term| term["value"].as_str())
        .collect();
    assert_eq!(listed, ["ODD", "hazard", "safety case", "ISO 26262"]);
    assert_eq!(
        all["glossary"][0]["definition"],
        "The conditions under which the system is designed to operate."
    );
    assert_eq!(all["glossary"][3]["kind"], "expression");
    let terms: Vec<u64> = g1["terms"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|term| term["term"].as_u64())
        .collect();
    assert_eq!(terms, [2, 0], "safety case, then ODD, not ODDS");
    // The SACM details: the class, and the declaration of an assertion only.
    assert_eq!(g1["sacm"]["class"], "Claim");
    assert_eq!(g1["sacm"]["declaration"], "asserted");
    let c1 = node(&all, "C1");
    assert_eq!(c1["sacm"]["class"], "ArtifactReference");
    assert!(c1["sacm"].get("declaration").is_none());
    // One argument package: the whole case and its module.
    assert_eq!(all["modules"].as_array().map_or(0, Vec::len), 1);
    assert_eq!(all["modules"][0]["module"]["name"], "MainArgument");

    // In Japanese, the descriptions and definitions are the Japanese ones.
    let mut core = Core::new(fonts(), Style::default(), "ja");
    core.open(&testdata("sacm/terms.sacm.xmi"));
    let ja = page_data(
        &mut core,
        PageReading {
            descriptions: true,
            glossary: true,
            ..PageReading::default()
        },
    );
    assert_eq!(ja["language"], "ja");
    assert_eq!(
        node(&ja, "G1")["statement"],
        "この論証は、ODD においてシステムが許容できる程度に安全であることを示す。"
    );
    let odd = ja["glossary"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|term| term["value"] == "ODD")
        .unwrap_or_else(|| panic!("ODD"));
    assert_eq!(odd["definition"], "システムが動作するよう設計された条件。");
}

/// Each case text the data carries says its own language (WCAG 3.1.2,
/// #1190): null for none, the value's read where the export's language has
/// none (LG5), and a row's label that of the name or statement it is.
#[test]
fn issue_1190_each_text_says_its_language() {
    let claim = |id: &str, name: &str, statement: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}">{name}<description xmi:id="d_{id}"><content>{statement}</content></description></argumentElement>"#
        )
    };
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="tp"><name content="Glossary"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="t1" value="ODD"><name lang="de" content="Einsatzbereich"/><description xmi:id="dt1"><content><value lang="ja" content="条件"/></content></description></terminologyElement>
    <terminologyElement xmi:type="sacm:Term" xmi:id="t2" value="ASIL"><name content="Integrity level"/><description xmi:id="dt2"><content><value xmi:type="sacm:ExpressionLangString" lang="ja" expression="t1"/></content></description></terminologyElement>
  </terminologyPackage>
  <artifactPackage xmi:id="ap"><name content="Files"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="r1"><name content="Report"/><location><value lang="de" content="Prüfbericht, Band 3"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="r2"><name content="Page"/><location><value content="https://example.org/a.pdf"/></location></artifactElement>
  </artifactPackage>
  <argumentPackage xmi:id="p"><name content="P"/>{}{}{}<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="r1 r2"><name content="Sn1"/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"/></argumentPackage>
</sacm:AssuranceCasePackage>"#,
        claim(
            "G1",
            r#"<name lang="de" content="Sicher"/>"#,
            r#"<value lang="en" content="Safe in its ODD at its ASIL."/>"#
        ),
        claim(
            "G2",
            r#"<name content="G2"/>"#,
            r#"<value lang="ja" content="安全である"/>"#
        ),
        claim(
            "G3",
            r#"<name content="Untagged"/>"#,
            r#"<value content="No language"/>"#
        ),
    );
    let mut core = Core::new(fonts(), Style::default(), "en");
    core.open(xml.as_bytes());
    let data = page_data(
        &mut core,
        PageReading {
            descriptions: true,
            glossary: true,
            evidence: true,
            ..PageReading::default()
        },
    );
    let said = |entry: &serde_json::Value, keys: &[&str]| -> Vec<Option<serde_json::Value>> {
        keys.iter().map(|key| entry.get(*key).cloned()).collect()
    };
    let node_keys = ["nameLanguage", "statementLanguage", "labelLanguage"];
    let tag = |tag: &str| Some(serde_json::json!(tag));
    let none = || Some(serde_json::Value::Null);
    assert_eq!(
        said(named(&data, "G1"), &node_keys),
        [tag("de"), tag("en"), tag("de")]
    );
    // Its name is its identifier again, so its row says its statement.
    assert_eq!(
        said(named(&data, "G2"), &node_keys),
        [none(), tag("ja"), tag("ja")]
    );
    assert_eq!(
        said(named(&data, "G3"), &node_keys),
        [none(), none(), none()]
    );
    let term_keys = ["nameLanguage", "definitionLanguage"];
    assert_eq!(
        said(&data["glossary"][0], &term_keys),
        [tag("de"), tag("ja")]
    );
    // A definition that reads as another term's text is in no language (L8),
    // "", not a name with none, which the viewer marks English (#1307).
    assert_eq!(data["glossary"][1]["definition"], "ODD");
    assert_eq!(said(&data["glossary"][1], &term_keys), [none(), tag("")]);
    assert_eq!(
        named(&data, "Sn1")["locations"],
        serde_json::json!(["Prüfbericht, Band 3", "https://example.org/a.pdf"])
    );
    assert_eq!(
        named(&data, "Sn1")["locationLanguages"],
        serde_json::json!(["de", null])
    );
    // The title says which of its words are the case's (a name untagged).
    let parts = |view: &serde_json::Value| view["titleParts"].clone();
    assert_eq!(
        parts(&data),
        serde_json::json!([{ "text": "Case " }, { "text": "Case", "language": null }])
    );
    // Without the descriptions, the row alone says its language.
    let data = page_data(&mut core, PageReading::default());
    assert_eq!(
        said(named(&data, "G2"), &node_keys),
        [none(), None, tag("ja")]
    );
    // A module's title: the interface's words about the two names.
    let mut core = opened("modular.sacm.xmi");
    let data = page_data(
        &mut core,
        PageReading {
            modules: true,
            ..PageReading::default()
        },
    );
    let modules = data["modules"].as_array().cloned().unwrap_or_default();
    let module = modules.iter().find(|view| view["architecture"] != true);
    let module = module.unwrap_or_else(|| panic!("a module"));
    let cut = parts(module);
    let pieces: Vec<(&str, bool)> = cut
        .as_array()
        .into_iter()
        .flatten()
        .map(|part| {
            (
                part["text"].as_str().unwrap_or_default(),
                part.get("language").is_some(),
            )
        })
        .collect();
    let whole: String = pieces.iter().map(|(text, _)| *text).collect();
    assert_eq!(module["title"], whole);
    let cases: Vec<bool> = pieces.iter().map(|(_, case)| *case).collect();
    assert_eq!(cases, [false, true, false, true], "{pieces:?}");
}

/// A module symbol of an architecture view says the language of the
/// description it reads (#1190, CA9).
#[test]
fn issue_1190_a_module_symbol_says_the_language_of_its_description() {
    let read = |language: &str| {
        let mut core = Core::new(fonts(), Style::default(), language);
        core.open(&testdata("sacm/architecture.sacm.xmi"));
        assert!(core.show_architecture(None));
        let data = page_data(
            &mut core,
            PageReading {
                descriptions: true,
                ..PageReading::default()
            },
        );
        assert_eq!(data["architecture"], true);
        let nodes = data["nodes"].as_array().into_iter().flatten();
        nodes
            .filter(|node| node["statement"].is_string())
            .map(|node| {
                assert_eq!(node["labelLanguage"], node["statementLanguage"]);
                node["statementLanguage"].clone()
            })
            .collect::<Vec<_>>()
    };
    for language in ["en", "ja"] {
        let said = read(language);
        assert!(
            said.contains(&serde_json::json!(language)),
            "{language}: {said:?}"
        );
    }
}

#[test]
fn x4_every_module_is_a_view_the_one_shown_first() {
    let mut core = opened("modular.sacm.xmi");
    let modules = PageReading {
        modules: true,
        ..PageReading::default()
    };
    let packages: Vec<String> = core
        .packages()
        .into_iter()
        .filter(|package| package.kind == "ArgumentPackage")
        .map(|package| package.id)
        .collect();
    assert!(packages.len() > 1, "setup: modules");
    // The whole case shown: every module after it.
    let whole = page_data(&mut core, modules);
    assert!(whole.get("module").is_none());
    let views: Vec<&str> = whole["modules"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|view| view["module"]["id"].as_str())
        .collect();
    assert_eq!(views, packages);
    assert_eq!(
        whole["modules"][1]["title"],
        "Module Braking of VehicleAssuranceCase"
    );
    // An away element's compartment opens the module of what it repeats.
    let away = whole["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["id"] == "away_goal_cited")
        .unwrap_or_else(|| panic!("away_goal_cited"));
    assert_eq!(away["opens"]["package"], "pkg_braking");
    assert_eq!(away["opens"]["select"], "BG1");
    // A module shown: it first, the others after.
    let braking = packages[1].clone();
    assert!(core.show_package(Some(&braking)));
    let shown = page_data(&mut core, modules);
    assert_eq!(shown["module"]["id"], braking.as_str());
    assert_eq!(shown["module"]["name"], "Braking");
    let others: Vec<&str> = shown["modules"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|view| view["module"]["id"].as_str())
        .collect();
    let expected: Vec<&str> = packages
        .iter()
        .map(String::as_str)
        .filter(|id| *id != braking)
        .collect();
    assert_eq!(others, expected);
    // Without modules, a compartment opens nothing: no view to open.
    assert!(core.show_package(None));
    let alone = page_data(&mut core, PageReading::default());
    assert!(alone.get("modules").is_none());
    assert!(
        alone["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|node| node.get("opens").is_none())
    );
}

#[test]
fn k1_a_contract_module_shown_is_the_diagram_exported_and_one_of_every_module() {
    // R30 (contracts plan CA5): the SVG and the interactive page draw the
    // contract module when it is shown, as the canvas does.
    let mut core = opened("contract.sacm.xmi");
    assert!(core.show_package(Some("contract_braking")));
    let exported = packed(
        &mut core,
        &request(ExportScope::Shown, ExportTheme::Light, "contract.sacm.xmi"),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let svg = text(&exported.bytes);
    for id in ["away_required", "away_provided", "away_context"] {
        assert!(svg.contains(&format!("id=\"af-{id}\"")), "{id}");
    }
    assert!(
        !svg.contains("id=\"af-G1\""),
        "the vehicle's goal is not in it"
    );
    let page = core
        .export_page(&page_request("contract.sacm.xmi", "void 0;"))
        .unwrap_or_else(|code| panic!("{code}"));
    let page = af_export::pack(&page, |face| core.font_bytes(face).unwrap_or_default())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let html = text(&page);
    assert!(html.contains("away_required") && !html.contains("\"G1\""));
    // Every module: the two modules and the contract module, as the Case
    // Explorer lists them.
    assert!(core.show_package(None));
    let exported = packed(
        &mut core,
        &request(
            ExportScope::Modules,
            ExportTheme::Light,
            "contract.sacm.xmi",
        ),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let names: Vec<String> = entries(&exported.bytes)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["Vehicle.svg", "Braking.svg", "BrakingContract.svg"]);
}

#[test]
fn k1_x4_a_contract_module_is_a_view_and_its_reference_opens_it_from_either_tab() {
    // R30 with X4: the page's views are every module's SVG export's, the
    // contract module among them, and a contract reference opens it from
    // its two tabs and its identifier, as the canvas does.
    let mut core = opened("contract.sacm.xmi");
    let modules = PageReading {
        modules: true,
        ..PageReading::default()
    };
    let whole = page_data(&mut core, modules);
    let views: Vec<&str> = whole["modules"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|view| view["module"]["id"].as_str())
        .collect();
    assert_eq!(views, ["pkg_vehicle", "pkg_braking", "contract_braking"]);
    let reference = whole["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["id"] == "ref_contract")
        .unwrap_or_else(|| panic!("ref_contract"));
    assert_eq!(reference["opens"]["package"], "contract_braking");
    assert_eq!(
        reference["opens"]["areas"].as_array().map(Vec::len),
        Some(3),
        "two tabs and the identifier: {reference}"
    );
    // The contract module shown: it first, the two modules after.
    assert!(core.show_package(Some("contract_braking")));
    let shown = page_data(&mut core, modules);
    assert_eq!(shown["module"]["id"], "contract_braking");
    let others: Vec<&str> = shown["modules"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|view| view["module"]["id"].as_str())
        .collect();
    assert_eq!(others, ["pkg_vehicle", "pkg_braking"]);
}

#[test]
fn a_module_of_modules_with_no_argument_is_its_architecture_view_and_no_argument_view() {
    // MX21 (a): it has no argument view; its architecture view (K3, CA9).
    let mut core = opened("nested-modules.sacm.xmi");
    let exported = packed(
        &mut core,
        &request(
            ExportScope::Modules,
            ExportTheme::Light,
            "nested-modules.sacm.xmi",
        ),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let files = entries(&exported.bytes);
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "System-architecture.svg",
            "Vehicle.svg",
            "Braking.svg",
            "Operations.svg"
        ]
    );
    let page = page_data(
        &mut core,
        PageReading {
            modules: true,
            ..PageReading::default()
        },
    );
    assert_eq!(
        view_ids(&page),
        [
            "pkg_system#architecture",
            "pkg_vehicle",
            "pkg_braking",
            "pkg_operations"
        ]
    );
    // The module reference naming it opens its architecture view.
    let reference = page["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["id"] == "ref_system")
        .unwrap_or_else(|| panic!("ref_system"));
    assert_eq!(reference["opens"]["package"], "pkg_system");
    assert_eq!(reference["opens"]["architecture"], true);
}

/// The ids of the views a page's data carries after its own, each with
/// `#architecture` for an architecture view (contracts plan CA9).
fn view_ids(data: &serde_json::Value) -> Vec<String> {
    data["modules"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|view| {
            let id = view["module"]["id"].as_str().unwrap_or_default();
            if view["architecture"] == true {
                format!("{id}#architecture")
            } else {
                id.to_owned()
            }
        })
        .collect()
}

#[test]
fn k3_the_architecture_view_shown_is_the_svg_exported_and_is_not_split() {
    let mut core = opened("architecture.sacm.xmi");
    assert!(core.show_architecture(None));
    let exported = packed(
        &mut core,
        &request(
            ExportScope::Shown,
            ExportTheme::Light,
            "architecture.sacm.xmi",
        ),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(exported.name, "architecture.svg");
    let svg = text(&exported.bytes);
    assert_eq!(first(svg, "title"), "Architecture of Architecture");
    assert_eq!(first(svg, "desc"), "6 modules, 1 contracts");
    for class in ["af-module-symbol", "af-contract-symbol", "af-connector"] {
        assert!(svg.contains(class), "{class}");
    }
    // A module of modules' view is titled as its module.
    assert!(core.show_architecture(Some("pkg_platform")));
    let platform = packed(
        &mut core,
        &request(
            ExportScope::Shown,
            ExportTheme::Light,
            "architecture.sacm.xmi",
        ),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(
        first(text(&platform.bytes), "title"),
        "Architecture of Platform of Architecture"
    );
    // Nothing to cut at: no cut offered, and a split asked is refused.
    let offer = core
        .export_split_offer("architecture.sacm.xmi")
        .expect("open");
    assert!(offer.cuts.is_empty());
    assert_eq!(
        core.export_svg(&split_request(&["pkg_sensors"])).err(),
        Some("AF-EXPORT-009")
    );
}

#[test]
fn k3_every_module_s_export_has_each_module_of_modules_architecture_view() {
    let mut core = opened("architecture.sacm.xmi");
    let exported = packed(
        &mut core,
        &request(
            ExportScope::Modules,
            ExportTheme::Light,
            "architecture.sacm.xmi",
        ),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let files = entries(&exported.bytes);
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Vehicle.svg",
            "Steering.svg",
            "Environment.svg",
            "Platform-architecture.svg",
            "Sensors.svg",
            "Compute.svg",
            "Braking.svg",
            "BrakingContract.svg",
            "Confidence.svg",
        ]
    );
    let platform = text(&files[3].1);
    assert_eq!(
        first(platform, "title"),
        "Architecture of Platform of Architecture"
    );
    assert!(platform.contains("af-module-symbol"));
    // A mixed module has both: its argument view, then its architecture view.
    let mut mixed = opened("nested-modules-mixed.sacm.xmi");
    let exported = packed(
        &mut mixed,
        &request(
            ExportScope::Modules,
            ExportTheme::Light,
            "nested-modules-mixed.sacm.xmi",
        ),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let names: Vec<String> = entries(&exported.bytes)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let at = |name: &str| names.iter().position(|each| each == name);
    assert!(
        at("System.svg").is_some() && at("System.svg") < at("System-architecture.svg"),
        "{names:?}"
    );
}

#[test]
fn k3_the_page_carries_architecture_views_that_symbols_and_references_open() {
    let mut core = opened("architecture.sacm.xmi");
    assert!(core.show_architecture(None));
    let modules = PageReading {
        modules: true,
        ..PageReading::default()
    };
    let whole = page_data(&mut core, modules);
    assert_eq!(whole["architecture"], true);
    assert!(whole.get("module").is_none());
    assert_eq!(
        view_ids(&whole),
        [
            "pkg_vehicle",
            "pkg_steering",
            "pkg_environment",
            "pkg_platform#architecture",
            "pkg_sensors",
            "pkg_compute",
            "pkg_braking",
            "contract_braking",
            "pkg_confidence",
        ]
    );
    // CA13: a symbol opens its module's argument view, a module of
    // modules' its architecture view, a click anywhere on it.
    let symbol = |id: &str| {
        whole["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|node| node["id"] == id)
            .unwrap_or_else(|| panic!("{id}"))
            .clone()
    };
    let vehicle = symbol("pkg_vehicle");
    assert_eq!(vehicle["kind"], "module");
    assert_eq!(vehicle["opens"]["package"], "pkg_vehicle");
    assert!(vehicle["opens"].get("architecture").is_none());
    // The whole symbol: its rectangle, within its bounds.
    let areas = vehicle["opens"]["areas"].as_array().expect("areas");
    assert_eq!(areas.len(), 1);
    let (area, bounds) = (&areas[0], &vehicle["bounds"]);
    let n = |value: &serde_json::Value, at: usize| value[at].as_f64().unwrap_or(f64::NAN);
    assert_eq!(n(area, 0), n(bounds, 0));
    assert_eq!(n(area, 2), n(bounds, 2));
    assert!(
        n(area, 1) >= n(bounds, 1) && n(area, 3) > 50.0,
        "{area} {bounds}"
    );
    let platform = symbol("pkg_platform");
    assert_eq!(platform["opens"]["package"], "pkg_platform");
    assert_eq!(platform["opens"]["architecture"], true);
    assert_eq!(symbol("contract_braking")["kind"], "contract");
    // The platform's own view is its architecture, shown first when shown.
    assert!(core.show_architecture(Some("pkg_platform")));
    let shown = page_data(&mut core, modules);
    assert_eq!(shown["architecture"], true);
    assert_eq!(shown["module"]["id"], "pkg_platform");
    assert!(
        !view_ids(&shown)
            .iter()
            .any(|id| id.starts_with("pkg_platform"))
    );
    // A module reference naming a module of modules with no argument opens
    // its architecture view, the only view it has.
    let mut nested = opened("nested-modules.sacm.xmi");
    let page = page_data(&mut nested, modules);
    assert_eq!(page.get("architecture"), None);
    let reference = node(&page, "System");
    assert_eq!(reference["opens"]["package"], "pkg_system");
    assert_eq!(reference["opens"]["architecture"], true);
}

#[test]
fn m11_the_page_carries_the_identifier_and_the_module_it_is_shown_with() {
    // MX22: two modules each number from G1. The whole case's page draws
    // `[Vehicle]G1`, and its data keeps the identifier itself, which a link
    // reads (DX21), and the module apart; the away goal has no module.
    let mut core = opened("modules-numbered-per-module.sacm.xmi");
    let data = page_data(&mut core, PageReading::default());
    let by_id = |id: &str| {
        data["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|node| node["id"] == id)
            .unwrap_or_else(|| panic!("{id}"))
            .clone()
    };
    assert_eq!(by_id("v_G1")["identifier"], "G1");
    assert_eq!(by_id("v_G1")["module"], "Vehicle");
    assert_eq!(by_id("b_G1")["module"], "Braking");
    assert!(by_id("v_away_G1").get("module").is_none());
    assert!(by_id("b_Sn2").get("module").is_none());
}

/// File ▸ Export ▸ Diagram for a Website… (X5): the page's request with a
/// stand-in module and README.
fn kit_request(file: &str) -> PageExport {
    let mut asked = page_request(file, "export {};");
    asked.kit = Some(ExportKit {
        readme: "{title}: <af-diagram src=\"af/{data}\"> in {script}, {stem}, {other}".to_owned(),
        unopened: KitUnopened {
            why: "Not from disk.".to_owned(),
            serve: "Serve it:".to_owned(),
            command: "serve .".to_owned(),
            open: "Open it.".to_owned(),
            instead: "Or the page.".to_owned(),
        },
    });
    asked
}

#[test]
fn x5_the_kit_is_a_zip_of_the_viewer_its_style_data_faces_picture_and_readme() {
    let mut core = opened("sacm_example_core_argument.sacm.xmi");
    let asked = kit_request("Brake #2.sacm.xmi");
    let export = core
        .export_page(&asked)
        .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(export.name(), "Brake #2.zip");
    // It crosses to the browser's export module as JSON and packs there to
    // the desktop's bytes (DX3).
    let json = serde_json::to_string(&export).unwrap_or_default();
    let crossed: af_export::Export =
        serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    let bytes = af_export::pack(&crossed, |face| core.font_bytes(face).unwrap_or_default())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let desktop = af_export::pack(&export, |face| core.font_bytes(face).unwrap_or_default())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(bytes == desktop, "the same bytes");
    let files = entries(&bytes);
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "README.txt",
            "index.html",
            "af-diagram-1.js",
            "af-diagram-1.css",
            "Brake #2.diagram.json",
            "Brake #2.svg",
            "Brake #2.sans.woff2",
            "Brake #2.sans-semibold.woff2",
            "Brake #2.mono.woff2",
            "OFL.txt",
            "layouts/shortcodes/af-diagram.html",
        ]
    );
    let file = |name: &str| {
        files
            .iter()
            .find(|(each, _)| each == name)
            .map(|(_, bytes)| text(bytes))
            .unwrap_or_else(|| panic!("{name}"))
    };
    // The README in the interface's words, its names filled.
    assert_eq!(
        file("README.txt"),
        "Case VehicleBrakingAssuranceCase: <af-diagram src=\"af/Brake%20%232.diagram.json\"> in af-diagram-1.js, Brake #2, {other}"
    );
    assert_eq!(file("af-diagram-1.js"), "export {};");
    // The style: the colours on the element, the families it sets, then the viewer's.
    let style = file("af-diagram-1.css");
    assert!(style.starts_with(":host{color-scheme:light dark;--af-ground:"));
    assert!(style.contains(":host([theme=dark]){color-scheme:dark;"));
    assert!(style.contains(".af-sans{font-family:var(--afv-sans)}"));
    assert!(style.ends_with(".afv-stage{cursor:grab}"));
    // The data names its faces, each a file of the kit, and every line's ends.
    let data: serde_json::Value = serde_json::from_str(file("Brake #2.diagram.json"))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        (data["format"].as_str(), data["version"].as_u64()),
        (Some("af-diagram"), Some(1))
    );
    let fonts: Vec<(String, u64, String)> = data["fonts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|font| {
            (
                font["family"].as_str().unwrap_or_default().to_owned(),
                font["weight"].as_u64().unwrap_or_default(),
                font["file"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        fonts,
        [
            ("sans".to_owned(), 400, "Brake #2.sans.woff2".to_owned()),
            (
                "sans".to_owned(),
                600,
                "Brake #2.sans-semibold.woff2".to_owned()
            ),
            ("mono".to_owned(), 400, "Brake #2.mono.woff2".to_owned()),
        ]
    );
    for (_, _, name) in &fonts {
        let (_, bytes) = files
            .iter()
            .find(|(each, _)| each == name)
            .unwrap_or_else(|| panic!("{name}"));
        assert_eq!(&bytes[..4], b"wOF2", "{name} is WOFF2");
    }
    let edges = data["edges"].as_array().map_or(0, Vec::len);
    assert!(edges > 0, "the lines");
    // The preview: the element on a page under the kit's policy, nothing inline.
    let index = file("index.html");
    assert!(index.contains(
        "content=\"default-src 'none'; script-src 'self'; connect-src 'self'; font-src 'self'\""
    ));
    assert!(
        index.contains(
            "<script type=\"module\" blocking=\"render\" src=\"af-diagram-1.js\"></script>"
        )
    );
    // Opened from disk, where the viewer cannot load, it says so in the interface's words (#1226).
    assert!(index.contains(
        "<af-diagram id=\"case\" src=\"Brake%20%232.diagram.json\">\n<p>Not from disk.</p>\n\
         <p>Serve it:</p>\n<pre><code>serve .</code></pre>\n<p>Open it.</p>\n<p>Or the page.</p>\n</af-diagram>"
    ));
    assert!(
        !index.contains("<style")
            && !index.contains("style=")
            && index.matches("<script").count() == 1
    );
    // The picture, light, with its faces; the faces' licence; Hugo's shortcode.
    assert!(file("Brake #2.svg").contains("@font-face"));
    assert!(file("OFL.txt").contains("SIL OPEN FONT LICENSE"));
    assert!(file("layouts/shortcodes/af-diagram.html").contains("relURL"));
    // The page is still the page.
    let mut page = asked.clone();
    page.kit = None;
    assert_eq!(
        core.export_page(&page)
            .map(|export| export.name().to_owned()),
        Ok("Brake #2.html".to_owned())
    );
}

#[test]
fn x5_the_kit_is_refused_as_the_page_is() {
    let asked = kit_request("a.sacm.xmi");
    let mut nothing = Core::new(fonts(), Style::default(), "en");
    assert_eq!(nothing.export_page(&asked).err(), Some("AF-EXPORT-001"));
    let mut core = opened("sacm_example_core_argument.sacm.xmi");
    core.start_proposal(None, None, 1.0);
    assert_eq!(core.export_page(&asked).err(), Some("AF-EXPORT-002"));
}

/// X7's choices, every one on.
fn x7_all() -> PageReading {
    PageReading {
        evidence: true,
        problems: true,
        findings: true,
        ..PageReading::default()
    }
}

/// `export-reading.sacm.xmi` with its review: F1 on G1 by a person who gave
/// a name, F2 on G3 by an agent's client, F3 resolved by a person, F4 on the
/// evidence Sn5, as the report the interface's tests open
/// (`ui/e2e/fixtures`) holds them.
fn x7_review() -> String {
    let mut core = opened("export-reading.sacm.xmi");
    for (node, problem, repair, reviewer) in [
        (
            "G1",
            "“Acceptably safe” is not defined.",
            Some("Name the risk acceptance criteria."),
            Some("Alice Example"),
        ),
        ("G3", "Two claims in one.", None, None),
        ("G2", "Says nothing of how far.", None, Some("Bob Example")),
    ] {
        let filed = core.file_finding(
            node,
            &["CL.1".to_owned()],
            problem,
            repair,
            reviewer,
            1_764_000_000_000.0,
        );
        assert!(
            matches!(filed, af_api::contract::ReviewResult::Done { .. }),
            "setup: {filed:?}"
        );
    }
    let resolved = core.resolve_finding(
        "F3",
        None,
        Some("Bob Example"),
        Some("Done by Bob Example."),
        1_764_000_000_001.0,
    );
    assert!(
        matches!(resolved, af_api::contract::ReviewResult::Done { .. }),
        "setup: {resolved:?}"
    );
    let filed = core.file_finding(
        "Sn5",
        &["EV.4".to_owned()],
        "Cites the whole report.",
        Some("Give the section and the table."),
        Some("Alice Example"),
        1_764_000_000_001.0,
    );
    assert!(
        matches!(filed, af_api::contract::ReviewResult::Done { .. }),
        "setup: {filed:?}"
    );
    let json = match core.write_review("export-reading.sacm.xmi", 1_764_000_000_002.0) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("setup: {other:?}"),
    };
    // F2 as an agent's client filed it (MF8): the report holds the name.
    let mut report: serde_json::Value =
        serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    report["findings"][1]["client"] = serde_json::json!("Claude Code");
    let mut written = serde_json::to_string_pretty(&report).unwrap_or_default();
    written.push('\n');
    written
}

fn x7_opened() -> Core {
    let mut core = opened("export-reading.sacm.xmi");
    let opened = core.open_review(x7_review().as_bytes(), 1_764_000_000_003.0);
    assert!(
        matches!(opened, af_api::contract::ReviewOpened::Opened { .. }),
        "setup: {opened:?}"
    );
    core
}

/// The review the interface's tests open: written again with
/// `AF_UPDATE_FIXTURES` set.
#[test]
fn x7_the_interface_fixture_is_the_review() {
    let json = x7_review();
    let path = format!(
        "{}/../../ui/e2e/fixtures/export-reading.review.json",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("AF_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &json).unwrap_or_else(|error| panic!("{path}: {error}"));
    }
    let held = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    assert_eq!(
        held.replace("\r\n", "\n"),
        json,
        "the fixture is the report"
    );
    // It names its reviewers and the agent, which the export never does.
    for name in ["Alice Example", "Bob Example", "Claude Code"] {
        assert!(json.contains(name), "setup: {name}");
    }
}

#[test]
fn x7_evidence_problems_and_findings_are_in_the_data_only_when_chosen() {
    let mut core = x7_opened();
    let none = page_data(&mut core, PageReading::default());
    assert!(none.get("problems").is_none() && none.get("findings").is_none());
    for key in ["locations", "problems", "findings", "mark"] {
        assert!(
            none["nodes"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|node| node.get(key).is_none()),
            "no {key}"
        );
    }
    // Each alone carries only itself.
    let mut only = |reading: PageReading| page_data(&mut core, reading);
    let evidence = only(PageReading {
        evidence: true,
        ..PageReading::default()
    });
    assert!(evidence.get("problems").is_none() && evidence.get("findings").is_none());
    assert!(node(&evidence, "Sn1").get("locations").is_some());
    assert!(node(&evidence, "G2").get("mark").is_none());
    let problems = only(PageReading {
        problems: true,
        ..PageReading::default()
    });
    assert!(problems.get("findings").is_none() && problems.get("problems").is_some());
    assert!(node(&problems, "Sn1").get("locations").is_none());
    assert!(node(&problems, "G1").get("mark").is_none());
    let findings = only(PageReading {
        findings: true,
        ..PageReading::default()
    });
    assert!(findings.get("problems").is_none() && findings.get("findings").is_some());
    assert!(node(&findings, "G1").get("mark").is_some());
    assert!(node(&findings, "G2").get("mark").is_none());
}

#[test]
fn x7_locations_are_the_cases_as_written_and_never_a_link() {
    let mut core = x7_opened();
    let data = page_data(&mut core, x7_all());
    assert_eq!(
        node(&data, "Sn1")["locations"],
        serde_json::json!([
            "https://example.org/reports/brake-0412.pdf",
            "mailto:safety@example.org",
            "C:\\Users\\author\\Documents\\brake-report.docx"
        ])
    );
    assert_eq!(
        node(&data, "Sn2")["locations"][0],
        "javascript:alert(document.domain)"
    );
    // The data says no link: the viewer makes one only of a web address
    // (DX15), with the browser's own parser.
    let json = data.to_string();
    assert!(!json.contains("href") && !json.contains("\"link\""));
    // A goal has no locations, nor evidence that cites none.
    assert!(node(&data, "G1").get("locations").is_none());
}

#[test]
fn x7_problems_are_the_lists_errors_and_warnings_as_codes() {
    let mut core = x7_opened();
    let data = page_data(&mut core, x7_all());
    let problems = data["problems"].as_array().cloned().unwrap_or_default();
    let codes: Vec<(&str, &str)> = problems
        .iter()
        .map(|problem| {
            (
                problem["code"].as_str().unwrap_or_default(),
                problem["severity"].as_str().unwrap_or_default(),
            )
        })
        .collect();
    // The error, then the warning; no information (the pre-checks'
    // candidates), and no open finding as a problem: findings are their own.
    assert_eq!(
        codes,
        [
            ("AF-GSN-005", "error"),
            ("AF-GSN-010", "warning"),
            ("AF-REG-001", "warning")
        ]
    );
    assert_eq!(
        problems[0]["elements"],
        serde_json::json!([
            { "id": "G3", "identifier": "G3", "kind": "goal" },
            { "id": "G4", "identifier": "G4", "kind": "goal" }
        ])
    );
    assert_eq!(problems[0]["requirement"], "GSN3-CORE-015");
    assert_eq!(problems[0]["arguments"], serde_json::json!([]));
    // On every node it names, by its index; the mark at the shape's corner.
    assert_eq!(node(&data, "G3")["problems"], serde_json::json!([0]));
    assert_eq!(node(&data, "G4")["problems"], serde_json::json!([0]));
    assert_eq!(node(&data, "G2")["problems"], serde_json::json!([1]));
    assert_eq!(node(&data, "Sn5")["problems"], serde_json::json!([2]));
    let g2 = node(&data, "G2");
    assert_eq!(
        g2["mark"][0],
        g2["bounds"][0].as_f64().unwrap_or_default() + g2["bounds"][2].as_f64().unwrap_or_default()
    );
    assert!(node(&data, "S1").get("problems").is_none());
    // Codes, never the core's sentences (DX23).
    for problem in &problems {
        assert!(problem.get("message").is_none() && problem.get("text").is_none());
    }
}

#[test]
fn x7_open_findings_have_their_guidelines_and_no_ones_name() {
    let mut core = x7_opened();
    let data = page_data(&mut core, x7_all());
    // Never a reviewer's or an agent's name, nor when it was filed (DX16).
    let json = data.to_string();
    for name in ["Alice Example", "Bob Example", "Claude Code"] {
        assert!(!json.contains(name), "{name} is in the data");
    }
    let findings = data["findings"].as_array().cloned().unwrap_or_default();
    // F3 is resolved: not shown.
    let ids: Vec<&str> = findings
        .iter()
        .map(|f| f["id"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(ids, ["F1", "F2", "F4"]);
    assert_eq!(findings[0]["node"], "G1");
    assert_eq!(findings[0]["guidelines"][0]["id"], "CL.1");
    assert!(
        findings[0]["guidelines"][0]["title"]
            .as_str()
            .is_some_and(|title| !title.is_empty())
    );
    assert_eq!(findings[0]["problem"], "“Acceptably safe” is not defined.");
    assert_eq!(findings[0]["repair"], "Name the risk acceptance criteria.");
    assert!(findings[1].get("repair").is_none() && findings[1].get("stale").is_none());
    assert_eq!(node(&data, "G1")["findings"], serde_json::json!([0]));
    assert_eq!(node(&data, "G3")["findings"], serde_json::json!([1]));
    assert_eq!(node(&data, "Sn5")["findings"], serde_json::json!([2]));
    assert_eq!(findings[2]["guidelines"][0]["id"], "EV.4");
    for key in [
        "reviewer",
        "client",
        "filedAt",
        "editedAt",
        "by",
        "sccgVersion",
        "filedAgainst",
    ] {
        assert!(
            !json.contains(&format!("\"{key}\"")),
            "{key} is in the data"
        );
    }
    // Nor as a problem, which names the agent in the app (FI10).
    assert!(!json.contains("AF-REVIEW-"));
}

#[test]
fn x7_a_stale_finding_says_so() {
    let mut core = x7_opened();
    let edited = core.set_text(
        "G1",
        af_api::contract::TextField::Statement,
        "The braking function is safe.",
    );
    assert!(
        !matches!(edited, af_api::contract::EditResult::Refused { .. }),
        "setup: {edited:?}"
    );
    let data = page_data(&mut core, x7_all());
    assert_eq!(data["findings"][0]["stale"], true);
}

/// Every element under `tree` that has the attribute `name`.
fn with_attribute(tree: &serde_json::Value, name: &str) -> usize {
    let own = usize::from(tree["attributes"].get(name).is_some());
    own + tree["children"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|child| child.is_object())
        .map(|child| with_attribute(child, name))
        .sum::<usize>()
}

#[test]
fn the_page_carries_the_legend_of_the_symbols_its_diagram_draws() {
    // #1320: the viewer's Legend lists what the diagram draws, each symbol
    // drawn as the diagram is, by its code, its drawing hidden beside its
    // name and holding no id the page could hold twice.
    let mut core = opened("acps.sacm.xmi");
    let data = page_data(&mut core, PageReading::default());
    let legend = data["legend"]
        .as_array()
        .unwrap_or_else(|| panic!("no legend in {:?}", data.get("legend")));
    let symbols: Vec<&str> = legend
        .iter()
        .filter_map(|entry| entry["symbol"].as_str())
        .collect();
    assert!(symbols.contains(&"goal"), "{symbols:?}");
    assert!(symbols.contains(&"assuranceClaimPoint"), "{symbols:?}");
    assert!(!symbols.contains(&"awayGoal"), "{symbols:?}");
    for entry in legend {
        assert!(entry["group"].is_string());
        let drawing = &entry["drawing"];
        assert_eq!(drawing["name"], "svg");
        assert_eq!(drawing["attributes"]["aria-hidden"], "true");
        assert_eq!(with_attribute(drawing, "id"), 0, "{entry}");
        assert_eq!(with_attribute(drawing, "aria-labelledby"), 0, "{entry}");
        // Nothing that finds the page's drawing, its nodes or its lines finds a symbol of the legend.
        let mut classes = Vec::new();
        classes_in(drawing, &mut classes);
        for taken in ["af-diagram", "af-nodes", "af-edges"] {
            assert!(
                !classes
                    .iter()
                    .any(|each| each.split(' ').any(|class| class == taken)),
                "{taken} in {entry}"
            );
        }
    }
}

/// #1683: the page's Legend lists the architecture view's symbols too.
#[test]
fn the_page_s_legend_lists_the_architecture_view_s_symbols() {
    let mut core = opened("architecture.sacm.xmi");
    assert!(core.show_architecture(None));
    let data = page_data(&mut core, PageReading::default());
    let symbols: Vec<&str> = data["legend"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["group"] == "architecture")
        .filter_map(|entry| entry["symbol"].as_str())
        .collect();
    assert_eq!(
        symbols,
        [
            "module",
            "contractModule",
            "interfaceConnector",
            "moduleSupportedBy",
            "moduleInContextOf",
            "moduleComposite",
            "moduleBothWays",
        ]
    );
}

/// Every class attribute of `element` and the elements in it.
fn classes_in(element: &serde_json::Value, out: &mut Vec<String>) {
    if let Some(class) = element["attributes"]["class"].as_str() {
        out.push(class.to_owned());
    }
    for child in element["children"].as_array().into_iter().flatten() {
        classes_in(child, out);
    }
}
