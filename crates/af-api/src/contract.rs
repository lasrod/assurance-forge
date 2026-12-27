//! The types that cross to the frontend. They serialize with serde as JSON in
//! camelCase, and `bindings/api.ts` declares the same shapes in TypeScript.
//!
//! The core sends codes and their arguments, never sentences: the frontend
//! words them in the interface language.

mod agents;
mod changes;
mod choices;
mod contracts;
mod details;
mod diagram;
mod edits;
mod exports;
mod files;
mod glossary;
mod guidelines;
mod languages;
mod opening;
mod overview;
mod patterns;
mod problems;
mod proposals;
mod registers;
mod review;

pub use agents::{
    AgentAsk, AgentClient, AgentFiled, AgentNeed, AgentRequest, AgentSaved, Agents, ReviewActivity,
    ReviewAsk, ReviewScope,
};
pub use changes::{
    ChangeDecision, ChangeImpact, ChangeInput, ChangeLine, ChangeReport, ChangeState,
    ChangeSuggestion, ChangeVerdict, ChangesOpened, Compared,
};
pub use choices::{
    AcpChoice, AcpChoices, AcpGoal, AcpKind, AcpRemoval, AddChoice, AddChoices, AwayCandidate,
    AwayChoice, AwayChoices, AwayModule, BallGone, ConfidenceArgument, ConnectTarget,
    ConnectTargets, DefeatChoice, ElementKind, LineRemoval, ModuleTarget, ModuleTargets, MoveLine,
    MoveTarget, MoveTargets, MultiplicityChoice, MultiplicityChoices, ReferenceChoice, Removal,
    RemovalCiter, RemovalNode, RemovalPublication, TextField, WhenHeld,
};
pub use contracts::{
    ContractParticipant, ContractParticipants, ContractTable, ContractTableElement,
    ContractTableHeld, ContractTableMatch, ContractTableModule, ContractTableParticipant,
    ContractTableReference,
};
pub use details::{
    Declaration, ElementAway, ElementDetails, ElementInstance, ElementReference, ElementSccg,
    ElementTerm, HeldLine, LineHolding, ModuleLine, ModuleLineEnd, ModuleRelation, NodeKind,
    PublicModule, PublicNarrowing, RelationshipDetails, RelationshipEnd, TermContextOf, ViewCode,
};
pub use diagram::{
    AcpMark, Arrowhead, AwayMark, Cross, Decorator, Diagram, DiagramAt, DiagramAtRef, DiagramEdge,
    DiagramNode, EdgeKind, Head, Legend, LegendEntry, LegendGroup, LegendSymbol, LineStyle,
    LinkMark, MultiplicityKind, MultiplicityMark, Outline, OutlineDescription, OutlineRelation,
    OutlineRow, Package, Point, Rect, Shape, TermMark, TextLine, TextRole,
};
pub use edits::{EditResult, History, Rebasing};
pub use exports::{
    ExportCut, ExportKit, ExportScope, ExportSplit, ExportSplitOffer, ExportTheme, ExportViewer,
    ExportWords, KitUnopened, PageExport, PageReading, SvgExport,
};
pub use files::{
    FoundRecovery, ImportClass, ImportItem, ImportOpened, ImportQuestions, ImportRefusal,
    ImportResult, KeepResult, LINKED_CODES, LINKED_MISSING, LINKED_NO_FOLDER, LINKED_NOT_ALLOWED,
    LINKED_NOT_CITED, LINKED_NOT_RELATIVE, LINKED_NOT_SACM, LINKED_OWN_FILE, LINKED_UNREADABLE,
    LinkResult, LinkedFile, LinkedState, RecoveryCopy, Relinked, ReviewOpened, ReviewWrite,
    SaveResult, WriteResult,
};
pub use glossary::{
    Glossary, GlossaryCategory, GlossaryCategoryName, GlossaryPackage, GlossaryTerm, GlossaryUse,
    GlossaryUseKind, GlossaryUses, NodeTermUses, TermField, TermKind, TermUse, TermUses,
};
pub use guidelines::{
    Guideline, GuidelineCategory, GuidelineDistinction, GuidelineExamples, GuidelineLicence,
    GuidelinePackage, GuidelinePass, GuidelinePrecheck, GuidelineProfile, GuidelineReference,
    GuidelineRepair, Guidelines, RetiredGuideline,
};
pub use languages::{
    EditLanguages, LangText, LangValue, SecondFrom, SecondLanguage, UntaggedTexts,
};
pub use opening::{
    ArgumentValue, DiagnosticCounts, FACES_WANTED, MessageArgument, OPEN_CANCELLED, OpenPhase,
    OpenResult, OpenedFile, Refusal,
};
pub use overview::{
    Overview, OverviewCounts, OverviewElement, OverviewGap, OverviewIncomplete, OverviewModule,
    OverviewPicture, OverviewReview,
};
pub use patterns::{
    FormAlternative, FormBall, FormChoice, FormParameter, InstantiateFormResult, LibraryPattern,
    PatternBall, PatternChoice, PatternFile, PatternForm, PatternFormResult, PatternParameter,
    PatternPreview, PatternSummary, PatternSummaryResult, PatternTopic, PatternTopicTexts,
    PatternUseAsk, PatternValue,
};
pub use problems::{
    Problem, ProblemElement, ProblemRepair, ProblemSeverity, ProblemSource, Problems,
    RenumberedNode,
};
pub use proposals::{
    ProposalChange, ProposalHeld, ProposalRenamed, ProposalState, ProposalStatus, ProposedPattern,
    Proposing, ProposingAfter, ReviewProposal,
};
pub use registers::{
    ArtifactField, CaseInput, CaseInputs, CitableEvidence, CitableRow, CoveredInput, CseAcp,
    CseAgainst, CseAway, CseClaim, CseJustification, CseLine, CsePiece, CseRegister, CseSide,
    EvidenceArtifact, EvidenceAway, EvidenceCited, EvidenceLocation, EvidenceNode,
    EvidenceRegister, EvidenceRow, EvidenceTarget,
};
pub use review::{
    Amendment, AssessGuideline, AssessmentCode, ChallengeEnding, ChallengeOutcome, DecidedInput,
    Doubt, FiledAgainst, FiledText, FindingChange, FindingShown, FindingState, FindingStatus,
    GuidelineCoverage, KeptDecision, KeptSuggestion, NoLongerApplies, NodeCoverage,
    PacketPackageShown, PacketPassShown, PacketPrecheckShown, PacketReason, PacketResult,
    PassCoverage, RecordResult, RequestKind, ResolvedShown, Review, ReviewAssessment,
    ReviewFinding, ReviewMark, ReviewPacket, ReviewRequestKept, ReviewRequestNode,
    ReviewRequestStatus, ReviewResult, ReviewSnapshot, StillApplies, SuppliedPackage, Unmarked,
};

#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The TypeScript declarations of every type this module gives, in one, as
/// `bindings/api.ts` holds them.
#[cfg(feature = "typescript")]
pub fn typescript() -> String {
    let cfg = ts_rs::Config::new();
    let declarations = [
        OpenResult::decl(&cfg),
        LinkedFile::decl(&cfg),
        LinkedState::decl(&cfg),
        LinkResult::decl(&cfg),
        OpenPhase::decl(&cfg),
        PatternFile::decl(&cfg),
        PatternParameter::decl(&cfg),
        PatternTopic::decl(&cfg),
        PatternForm::decl(&cfg),
        FormParameter::decl(&cfg),
        FormBall::decl(&cfg),
        FormChoice::decl(&cfg),
        FormAlternative::decl(&cfg),
        PatternFormResult::decl(&cfg),
        InstantiateFormResult::decl(&cfg),
        PatternSummary::decl(&cfg),
        PatternSummaryResult::decl(&cfg),
        LibraryPattern::decl(&cfg),
        PatternPreview::decl(&cfg),
        PatternUseAsk::decl(&cfg),
        PatternValue::decl(&cfg),
        PatternBall::decl(&cfg),
        PatternChoice::decl(&cfg),
        OpenedFile::decl(&cfg),
        Guidelines::decl(&cfg),
        ElementSccg::decl(&cfg),
        GuidelineLicence::decl(&cfg),
        GuidelineCategory::decl(&cfg),
        Guideline::decl(&cfg),
        GuidelineExamples::decl(&cfg),
        GuidelineReference::decl(&cfg),
        GuidelineRepair::decl(&cfg),
        GuidelineDistinction::decl(&cfg),
        RetiredGuideline::decl(&cfg),
        GuidelineProfile::decl(&cfg),
        GuidelinePass::decl(&cfg),
        GuidelinePrecheck::decl(&cfg),
        GuidelinePackage::decl(&cfg),
        DiagnosticCounts::decl(&cfg),
        Refusal::decl(&cfg),
        MessageArgument::decl(&cfg),
        ArgumentValue::decl(&cfg),
        DiagramAt::decl(&cfg),
        ElementDetails::decl(&cfg),
        ElementTerm::decl(&cfg),
        TermContextOf::decl(&cfg),
        RelationshipDetails::decl(&cfg),
        RelationshipEnd::decl(&cfg),
        ModuleLine::decl(&cfg),
        ModuleLineEnd::decl(&cfg),
        ModuleRelation::decl(&cfg),
        Declaration::decl(&cfg),
        LineHolding::decl(&cfg),
        HeldLine::decl(&cfg),
        ViewCode::decl(&cfg),
        NodeKind::decl(&cfg),
        Overview::decl(&cfg),
        OverviewModule::decl(&cfg),
        OverviewPicture::decl(&cfg),
        OverviewCounts::decl(&cfg),
        OverviewElement::decl(&cfg),
        OverviewGap::decl(&cfg),
        OverviewIncomplete::decl(&cfg),
        OverviewReview::decl(&cfg),
        Outline::decl(&cfg),
        OutlineDescription::decl(&cfg),
        OutlineRow::decl(&cfg),
        OutlineRelation::decl(&cfg),
        Package::decl(&cfg),
        Point::decl(&cfg),
        Rect::decl(&cfg),
        Shape::decl(&cfg),
        TextRole::decl(&cfg),
        AcpMark::decl(&cfg),
        MultiplicityKind::decl(&cfg),
        MultiplicityMark::decl(&cfg),
        AcpKind::decl(&cfg),
        AcpChoice::decl(&cfg),
        AcpGoal::decl(&cfg),
        AcpChoices::decl(&cfg),
        MultiplicityChoice::decl(&cfg),
        MultiplicityChoices::decl(&cfg),
        BallGone::decl(&cfg),
        TextLine::decl(&cfg),
        TermMark::decl(&cfg),
        LinkMark::decl(&cfg),
        Cross::decl(&cfg),
        Decorator::decl(&cfg),
        AwayMark::decl(&cfg),
        DiagramNode::decl(&cfg),
        EdgeKind::decl(&cfg),
        LineStyle::decl(&cfg),
        Arrowhead::decl(&cfg),
        Head::decl(&cfg),
        DiagramEdge::decl(&cfg),
        Diagram::decl(&cfg),
        Legend::decl(&cfg),
        LegendEntry::decl(&cfg),
        LegendSymbol::decl(&cfg),
        LegendGroup::decl(&cfg),
        ElementKind::decl(&cfg),
        TextField::decl(&cfg),
        WhenHeld::decl(&cfg),
        AddChoice::decl(&cfg),
        AddChoices::decl(&cfg),
        DefeatChoice::decl(&cfg),
        AwayChoice::decl(&cfg),
        AwayCandidate::decl(&cfg),
        AwayModule::decl(&cfg),
        ReferenceChoice::decl(&cfg),
        AwayChoices::decl(&cfg),
        ContractParticipant::decl(&cfg),
        ContractParticipants::decl(&cfg),
        ContractTable::decl(&cfg),
        ContractTableModule::decl(&cfg),
        ContractTableParticipant::decl(&cfg),
        ContractTableElement::decl(&cfg),
        ContractTableMatch::decl(&cfg),
        ContractTableHeld::decl(&cfg),
        ContractTableReference::decl(&cfg),
        RemovalCiter::decl(&cfg),
        PublicNarrowing::decl(&cfg),
        PublicModule::decl(&cfg),
        ElementAway::decl(&cfg),
        ElementInstance::decl(&cfg),
        ElementReference::decl(&cfg),
        RemovalNode::decl(&cfg),
        Removal::decl(&cfg),
        RemovalPublication::decl(&cfg),
        ConfidenceArgument::decl(&cfg),
        AcpRemoval::decl(&cfg),
        LineRemoval::decl(&cfg),
        MoveTarget::decl(&cfg),
        MoveLine::decl(&cfg),
        MoveTargets::decl(&cfg),
        ModuleTarget::decl(&cfg),
        ModuleTargets::decl(&cfg),
        ConnectTarget::decl(&cfg),
        ConnectTargets::decl(&cfg),
        RenumberedNode::decl(&cfg),
        Glossary::decl(&cfg),
        EvidenceRegister::decl(&cfg),
        EvidenceRow::decl(&cfg),
        EvidenceNode::decl(&cfg),
        EvidenceTarget::decl(&cfg),
        EvidenceAway::decl(&cfg),
        EvidenceCited::decl(&cfg),
        EvidenceLocation::decl(&cfg),
        EvidenceArtifact::decl(&cfg),
        CoveredInput::decl(&cfg),
        CaseInputs::decl(&cfg),
        CaseInput::decl(&cfg),
        ChangesOpened::decl(&cfg),
        ChangeImpact::decl(&cfg),
        ChangeReport::decl(&cfg),
        ChangeLine::decl(&cfg),
        ChangeState::decl(&cfg),
        ChangeDecision::decl(&cfg),
        ChangeSuggestion::decl(&cfg),
        ChangeInput::decl(&cfg),
        Compared::decl(&cfg),
        CitableEvidence::decl(&cfg),
        CitableRow::decl(&cfg),
        ArtifactField::decl(&cfg),
        CseRegister::decl(&cfg),
        CseClaim::decl(&cfg),
        CsePiece::decl(&cfg),
        CseAgainst::decl(&cfg),
        CseJustification::decl(&cfg),
        CseLine::decl(&cfg),
        CseAway::decl(&cfg),
        CseSide::decl(&cfg),
        CseAcp::decl(&cfg),
        GlossaryPackage::decl(&cfg),
        GlossaryCategory::decl(&cfg),
        GlossaryCategoryName::decl(&cfg),
        TermKind::decl(&cfg),
        GlossaryTerm::decl(&cfg),
        TermField::decl(&cfg),
        GlossaryUses::decl(&cfg),
        GlossaryUseKind::decl(&cfg),
        GlossaryUse::decl(&cfg),
        TermUses::decl(&cfg),
        NodeTermUses::decl(&cfg),
        TermUse::decl(&cfg),
        ProblemRepair::decl(&cfg),
        EditResult::decl(&cfg),
        History::decl(&cfg),
        Rebasing::decl(&cfg),
        ReviewWrite::decl(&cfg),
        ReviewOpened::decl(&cfg),
        WriteResult::decl(&cfg),
        ImportQuestions::decl(&cfg),
        ImportItem::decl(&cfg),
        ImportClass::decl(&cfg),
        ImportRefusal::decl(&cfg),
        ImportResult::decl(&cfg),
        ImportOpened::decl(&cfg),
        SaveResult::decl(&cfg),
        Relinked::decl(&cfg),
        RecoveryCopy::decl(&cfg),
        FoundRecovery::decl(&cfg),
        KeepResult::decl(&cfg),
        Problems::decl(&cfg),
        Problem::decl(&cfg),
        ProblemElement::decl(&cfg),
        ProblemSeverity::decl(&cfg),
        ProblemSource::decl(&cfg),
        Review::decl(&cfg),
        ReviewFinding::decl(&cfg),
        FiledAgainst::decl(&cfg),
        FiledText::decl(&cfg),
        FindingStatus::decl(&cfg),
        FindingShown::decl(&cfg),
        ResolvedShown::decl(&cfg),
        StillApplies::decl(&cfg),
        NoLongerApplies::decl(&cfg),
        Amendment::decl(&cfg),
        FindingState::decl(&cfg),
        FindingChange::decl(&cfg),
        ReviewResult::decl(&cfg),
        ReviewMark::decl(&cfg),
        ReviewAssessment::decl(&cfg),
        ReviewSnapshot::decl(&cfg),
        SuppliedPackage::decl(&cfg),
        AssessmentCode::decl(&cfg),
        NodeCoverage::decl(&cfg),
        PassCoverage::decl(&cfg),
        GuidelineCoverage::decl(&cfg),
        AssessGuideline::decl(&cfg),
        KeptDecision::decl(&cfg),
        KeptSuggestion::decl(&cfg),
        DecidedInput::decl(&cfg),
        ChangeVerdict::decl(&cfg),
        Unmarked::decl(&cfg),
        PacketResult::decl(&cfg),
        ReviewPacket::decl(&cfg),
        PacketPassShown::decl(&cfg),
        PacketPackageShown::decl(&cfg),
        PacketReason::decl(&cfg),
        PacketPrecheckShown::decl(&cfg),
        ReviewProposal::decl(&cfg),
        ProposedPattern::decl(&cfg),
        EditLanguages::decl(&cfg),
        SecondFrom::decl(&cfg),
        SecondLanguage::decl(&cfg),
        UntaggedTexts::decl(&cfg),
        LangText::decl(&cfg),
        LangValue::decl(&cfg),
        PatternTopicTexts::decl(&cfg),
        ProposalChange::decl(&cfg),
        ProposalStatus::decl(&cfg),
        ProposalState::decl(&cfg),
        ProposalHeld::decl(&cfg),
        ProposalRenamed::decl(&cfg),
        Proposing::decl(&cfg),
        ProposingAfter::decl(&cfg),
        Agents::decl(&cfg),
        AgentAsk::decl(&cfg),
        AgentNeed::decl(&cfg),
        AgentClient::decl(&cfg),
        AgentRequest::decl(&cfg),
        ReviewActivity::decl(&cfg),
        AgentFiled::decl(&cfg),
        AgentSaved::decl(&cfg),
        ReviewAsk::decl(&cfg),
        ReviewScope::decl(&cfg),
        RequestKind::decl(&cfg),
        Doubt::decl(&cfg),
        ChallengeOutcome::decl(&cfg),
        ChallengeEnding::decl(&cfg),
        RecordResult::decl(&cfg),
        ReviewRequestKept::decl(&cfg),
        ReviewRequestNode::decl(&cfg),
        ReviewRequestStatus::decl(&cfg),
        SvgExport::decl(&cfg),
        ExportScope::decl(&cfg),
        ExportTheme::decl(&cfg),
        ExportWords::decl(&cfg),
        ExportSplit::decl(&cfg),
        ExportCut::decl(&cfg),
        ExportSplitOffer::decl(&cfg),
        PageExport::decl(&cfg),
        ExportViewer::decl(&cfg),
        ExportKit::decl(&cfg),
        KitUnopened::decl(&cfg),
        PageReading::decl(&cfg),
    ];
    let mut out = String::from(
        "// Generated from crates/af-api/src/contract.rs and contract/ by its tests; do not edit.\n\
         // To regenerate: AF_UPDATE_BINDINGS=1 cargo test -p af-api --test bindings\n",
    );
    for declaration in declarations {
        out.push('\n');
        out.push_str("export ");
        out.push_str(&declaration);
        out.push('\n');
    }
    out
}
