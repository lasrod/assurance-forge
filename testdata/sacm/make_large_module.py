"""Writes modular-large.sacm.xmi into the folder given (run once; the file is committed as written).

`contract-table.sacm.xmi` with its sensing module made too wide to fit whole on
the canvas at the 10% least zoom: a goal argued over 80 channels, each an
undeveloped goal. The elements other modules lead to are at its two ends.

    python -I testdata/sacm/make_large_module.py testdata/sacm
"""
import os
import sys
from xml.sax.saxutils import quoteattr

CHANNELS = 80


def ident(eid, identifier):
    return (
        f'<taggedValue xmi:id="tv_{eid}"><key><value content="assuranceForge.gsn.identifier" /></key>'
        f"<content><value content={quoteattr(identifier)} /></content></taggedValue>"
    )


def element(kind, eid, name, identifier, en, ja=None, extra=""):
    values = f"<value lang=\"en\" content={quoteattr(en)} />" + (f"<value lang=\"ja\" content={quoteattr(ja)} />" if ja else "")
    return (
        f'    <argumentElement xmi:type="sacm:{kind}" xmi:id="{eid}"{extra}>\n'
        f"      <name content={quoteattr(name)} />\n"
        f"      {ident(eid, identifier)}\n"
        f'      <description xmi:id="d_{eid}"><content>{values}</content></description>\n'
        f"    </argumentElement>"
    )


def citation(kind, eid, cited, declared=True):
    decl = ' assertionDeclaration="asCited"' if declared else ""
    return (
        f'    <argumentElement xmi:type="sacm:{kind}" xmi:id="{eid}" isCitation="true" citedElement="{cited}"{decl}>\n'
        f'      <name content="" />\n'
        f"    </argumentElement>"
    )


def rel(kind, eid, sources, target, reasoning=None):
    r = f' reasoning="{reasoning}"' if reasoning else ""
    return (
        f'    <argumentElement xmi:type="sacm:{kind}" xmi:id="{eid}" source="{sources}" target="{target}"{r}>\n'
        f'      <name content="{eid}" />\n'
        f"    </argumentElement>"
    )


def indent(text):
    return "\n".join("  " + line for line in text.split("\n"))


if len(sys.argv) != 2:
    sys.exit(__doc__)

channels = [f"s_G{100 + n}" for n in range(1, CHANNELS + 1)]
first, last = channels[0], channels[-1]

sensing = [
    element("Claim", "s_G0", "SensingSafe", "G0", "Every sensing channel is adequate for braking.", "すべての検知チャネルは制動に十分である。"),
    element("ArgumentReasoning", "s_S1", "ByChannel", "S1", "Argument over each sensing channel.", "各検知チャネルについての論証。"),
    element("Claim", "s_G1", "WheelSpeedSensed", "G1", "Wheel speed is sensed accurately enough for braking.", "車輪速度は、制動に十分な精度で検知される。"),
    element("ArtifactReference", "s_Sn1", "SensorTests", "Sn1", "Wheel speed sensor test report.", "車輪速センサーの試験報告書。"),
]
for n, eid in enumerate(channels, start=1):
    # The first channel is marked undeveloped and yet supported: one warning, at the module's left end.
    sensing.append(
        element("Claim", eid, f"Channel{n}Adequate", f"G{100 + n}", f"Sensing channel {n} is adequate for braking.", f"検知チャネル {n} は制動に十分である。", ' assertionDeclaration="needsSupport"')
    )
sensing += [
    element("ArtifactReference", "s_Sn101", "Channel1Tests", "Sn101", "Channel 1 test report.", "チャネル 1 の試験報告書。"),
    element("Claim", "s_G2", "SensorLoadsSafe", "G2", "The sensors withstand the braking loads.", "センサーは制動時の荷重に耐える。"),
    citation("Claim", "s_away_braking", "api_b_G1"),
    # The away context the contract table's reference leads to, at the module's right end.
    citation("ArtifactReference", "s_away_market", "api_v_C1", declared=False),
    rel("AssertedInference", "s_inf_channels", " ".join(["s_G1", *channels]), "s_G0", "s_S1"),
    rel("AssertedEvidence", "s_ev_tests", "s_Sn1", "s_G1"),
    rel("AssertedEvidence", "s_ev_first", "s_Sn101", first),
    rel("AssertedInference", "s_inf_loads", "s_away_braking", "s_G2"),
    rel("AssertedContext", "s_ctx_last", "s_away_market", last),
    "\n".join(
        [
            '    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_sensing" implements="pkg_sensing">',
            '      <name content="SensingInterface" />',
            indent(citation("Claim", "api_s_G1", "s_G1")),
            indent(citation("Claim", "api_s_last", last)),
            "    </argumentElement>",
        ]
    ),
]

vehicle = [
    element("Claim", "v_G1", "VehicleSafe", "G1", "The vehicle is acceptably safe to drive on public roads.", "車両は、公道を走行するうえで許容できる程度に安全である。"),
    element("ArgumentReasoning", "v_S1", "ByFunction", "S1", "Argument over each vehicle function.", "車両の各機能についての論証。"),
    element("Claim", "v_G2", "BrakingSafe", "G2", "Braking is acceptably safe.", "制動は許容できる程度に安全である。"),
    element("Claim", "v_G4", "SensingChannelSafe", "G4", "The last sensing channel is acceptably safe.", "最後の検知チャネルは許容できる程度に安全である。"),
    element("ArtifactReference", "v_C1", "Market", "C1", "Passenger cars sold in Europe.", "欧州で販売される乗用車。"),
    # An away goal citing the sensing module's last channel, at its right end, through its interface.
    citation("Claim", "v_away_last", "api_s_last"),
    '    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="v_ref_contract" referencedArtifactElement="contract_vehicle">\n'
    '      <name content="" />\n'
    "    </argumentElement>",
    rel("AssertedInference", "v_inf_functions", "v_G2 v_G4", "v_G1", "v_S1"),
    rel("AssertedEvidence", "v_ev_contract", "v_ref_contract", "v_G2"),
    rel("AssertedInference", "v_inf_last", "v_away_last", "v_G4"),
    rel("AssertedContext", "v_ctx_G1", "v_C1", "v_G1"),
    "\n".join(
        [
            '    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_vehicle" implements="pkg_vehicle">',
            '      <name content="VehicleInterface" />',
            indent(citation("Claim", "api_v_G2", "v_G2")),
            indent(citation("ArtifactReference", "api_v_C1", "v_C1", declared=False)),
            "    </argumentElement>",
        ]
    ),
]

braking = [
    element("Claim", "b_G1", "BrakingSystemSafe", "G1", "The braking system stops the vehicle within the required distance.", "制動システムは、要求される距離内で車両を停止させる。"),
    element("ArtifactReference", "b_Sn1", "BrakeTestReport", "Sn1", "Brake test report.", "ブレーキ試験報告書。"),
    rel("AssertedEvidence", "b_ev_test", "b_Sn1", "b_G1"),
    "\n".join(
        [
            '    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_braking" implements="pkg_braking">',
            '      <name content="BrakingInterface" />',
            indent(citation("Claim", "api_b_G1", "b_G1")),
            "    </argumentElement>",
        ]
    ),
]

contract = [
    citation("Claim", "away_v_G2", "api_v_G2"),
    citation("Claim", "away_b_G1", "api_b_G1"),
    citation("Claim", "away_s_G1", "api_s_G1"),
    rel("AssertedInference", "inf_contract", "away_b_G1 away_s_G1", "away_v_G2"),
]


def package(eid, name, elements, head=""):
    body = "\n".join(elements)
    return f'  <argumentPackage{head} xmi:id="{eid}">\n    <name content="{name}" />\n{body}\n  </argumentPackage>'


text = "\n".join(
    [
        '<?xml version="1.0" encoding="UTF-8"?>',
        '<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case_modular_large">',
        '  <name content="ModularLarge" />',
        "  <!-- Written by make_large_module.py. The sensing module is too wide to fit whole on the canvas at the 10% least zoom. -->",
        package("pkg_sensing", "Sensing", sensing),
        package("pkg_vehicle", "Vehicle", vehicle),
        package("pkg_braking", "Braking", braking),
        package(
            "contract_vehicle",
            "VehicleContract",
            contract,
            ' xmi:type="sacm:ArgumentPackageBinding" participantPackage="api_vehicle api_braking api_sensing"',
        ),
        "</sacm:AssuranceCasePackage>",
        "",
    ]
)

with open(os.path.join(sys.argv[1], "modular-large.sacm.xmi"), "w", encoding="utf-8", newline="\n") as out:
    out.write(text)
