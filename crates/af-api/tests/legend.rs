//! The legend of GSN's symbols (#1320): `Core::legend` gives every symbol's
//! diagram by its code, as af-layout makes it, and the symbols the diagram
//! shown draws, which follow the diagram as it changes.

use af_api::Core;
use af_api::contract::{LegendGroup, LegendSymbol, OpenResult};
use af_layout::legend::Symbol;
use af_layout::{Fonts, Style};

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn core() -> Core {
    let fonts = Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    Core::new(fonts, Style::default(), "en")
}

fn code<T: serde::Serialize>(value: T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

#[test]
fn every_symbol_comes_with_its_diagram_by_the_code_af_layout_gives_it() {
    let mut core = core();
    let legend = core.legend().unwrap_or_else(|| panic!("no legend"));
    let codes: Vec<String> = legend
        .entries
        .iter()
        .map(|entry| code(entry.symbol))
        .collect();
    let expected: Vec<&str> = Symbol::ALL.iter().map(|symbol| symbol.code()).collect();
    assert_eq!(codes, expected);
    for (entry, symbol) in legend.entries.iter().zip(Symbol::ALL) {
        assert_eq!(code(entry.group), symbol.group().code());
        assert!(!entry.diagram.nodes.is_empty() || !entry.diagram.edges.is_empty());
    }
    // Nothing open: nothing is in the case.
    assert!(legend.used.is_empty());
}

#[test]
fn in_this_case_is_what_the_diagram_shown_draws() {
    let mut core = core();
    let opened = core.open(&testdata("sacm/assurance-forge-example.sacm.xmi"));
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    let legend = core.legend().unwrap_or_else(|| panic!("no legend"));
    for symbol in [
        LegendSymbol::Goal,
        LegendSymbol::Strategy,
        LegendSymbol::SupportedBy,
        LegendSymbol::Undeveloped,
        LegendSymbol::AssuranceClaimPoint,
    ] {
        assert!(legend.used.contains(&symbol), "{:?}", legend.used);
    }
    assert!(!legend.used.contains(&LegendSymbol::AwayGoal));
    assert!(
        legend
            .entries
            .iter()
            .any(|entry| entry.group == LegendGroup::Modules)
    );
}

#[test]
fn in_the_architecture_view_in_this_case_is_exactly_what_it_draws() {
    // #1683.
    let mut core = core();
    let opened = core.open(&testdata("sacm/architecture.sacm.xmi"));
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    let used = |core: &mut Core| core.legend().map(|legend| legend.used).unwrap_or_default();
    assert!(core.show_package(None));
    let argument = used(&mut core);
    assert!(argument.contains(&LegendSymbol::Goal), "{argument:?}");
    assert!(!argument.contains(&LegendSymbol::Module), "{argument:?}");
    // The whole case's: support, context, both, and a line both ways.
    assert!(core.show_architecture(None));
    assert_eq!(
        used(&mut core),
        [
            LegendSymbol::Module,
            LegendSymbol::ContractModule,
            LegendSymbol::InterfaceConnector,
            LegendSymbol::ModuleSupportedBy,
            LegendSymbol::ModuleInContextOf,
            LegendSymbol::ModuleComposite,
            LegendSymbol::ModuleBothWays,
        ]
    );
    // A module of modules': what it draws, and no more.
    assert!(core.show_architecture(Some("pkg_platform")));
    let platform = used(&mut core);
    assert!(platform.contains(&LegendSymbol::Module), "{platform:?}");
    assert!(
        !platform.contains(&LegendSymbol::ContractModule),
        "{platform:?}"
    );
}

#[test]
fn in_this_case_follows_an_edit() {
    let mut core = core();
    let opened = core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    let OpenResult::Opened { revision, .. } = opened else {
        panic!("{opened:?}");
    };
    let before = core.legend().map(|legend| legend.used).unwrap_or_default();
    assert!(!before.contains(&LegendSymbol::Justification), "{before:?}");
    let added = core.add(
        Some("cl_top"),
        af_api::contract::ElementKind::Justification,
        revision,
    );
    assert!(
        matches!(added, af_api::contract::EditResult::Applied { .. }),
        "{added:?}"
    );
    let after = core.legend().map(|legend| legend.used).unwrap_or_default();
    assert!(after.contains(&LegendSymbol::Justification), "{after:?}");
}
