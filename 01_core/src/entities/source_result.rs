//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/source_result.md
//! @prompt-hash 6836ebc4
//! @layer L1
//! @updated 2026-10-05

use crate::entities::span::{Span, Spanned};

/// Severidade de um diagnóstico do compilador.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Severity {
    /// Erro fatal.
    Error,
    /// Aviso não-fatal.
    Warning,
}

/// Ponto de rastreio para stack traces de erros de compilação.
///
/// Variantes baseadas em `typst-library/src/diag.rs` — EcoString → String (ADR-0015).
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Tracepoint {
    /// Uma chamada de função com nome opcional.
    Call(Option<String>),
    /// Aplicação de uma show rule.
    Show(String),
    /// Import de um módulo.
    Import(String),
    /// Include de um módulo.
    Include(String),
}

macro_rules! message_keys {
    ($($key:ident),* $(,)?) => {
        /// The identity of one diagnostic message of the language (ADR-0133).
        ///
        /// A closed set: L2 owns the text of each key, per locale.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum MessageKey {
            $($key,)*
        }

        impl MessageKey {
            /// Every key, in declaration order.
            pub const ALL: &'static [MessageKey] = &[$(MessageKey::$key,)*];

            /// The variant's name, which is the catalog's key.
            pub fn name(self) -> &'static str {
                match self {
                    $(MessageKey::$key => stringify!($key),)*
                }
            }
        }
    };
}

message_keys! {
    MissingArgument,
    UnexpectedArgument,
    UnexpectedNamedArgument,
    PositionalNamed,
    TryRemovingName,
    ExpectedFound,
    IntegerTooLarge,
    IntegerTooSmall,
    ValueDoesNotFitI64,
    TryUsingFloat,
    StringMustNotBeEmpty,
    StringInvalidDigits,
    StringInvalidDigitsBase,
    BaseOnlyForStrings,
    BaseOutOfRange,
    NumberTooLarge,
    InvalidFloat,
    NumberMustNotBeZero,
    External,
    ResultTooLarge,
    ResultNotReal,
    NumberMustBeAtLeastZero,
    NumberMustBePositive,
    NumberOutOfRange,
    RatioOutOfRange,
    CannotTakeAbsoluteLength,
    ExpectedAtLeastOneValue,
    MaxLessThanMin,
    MinMustNotBeNaN,
    MaxMustNotBeNaN,
    ValueAtLeastOne,
    ValueBetweenExclusive,
    ValueBetween,
    ValueMustBePositive,
    ExponentNotNormal,
    ExponentTooLarge,
    BaseNotNormal,
    DivisorMustNotBeZero,
    DividendTooSmall,
    PMustBeGreaterThanZero,
    CannotApplyDecimalFloat,
    TryCastingDecimalToFloat,
    ZeroPowZero,
    CannotTakeSquareRootOfNegative,
    CannotTakeZerothRoot,
    NoRealEvenRootOfNegative,
    ContextRequired,
    TryWrappingInContext,
    ContextShouldWrapDependents,
    ExpectedElement,
    CounterSelectorUnsupported,
    CounterSelectorEmpty,
    SelectorMatchesNothing,
    SelectorMatchesMultiple,
    ExpectedAtLeastOneVariant,
    InvalidVariantValue,
    VariantValueOneGrapheme,
    VariantArrayTwoEntries,
    TimeInvalid,
    TimeIncomplete,
    MonthInvalid,
    DateInvalid,
    DateIncomplete,
    DateOrTimeMustBeComplete,
    AddTimeArguments1,
    AddTimeArguments2,
    AddTimeArguments3,
    AddDateArguments1,
    AddDateArguments2,
    AddDateArguments3,
    CannotConvertColor,
    ExpectedEndian,
    ExpectedEndianFound,
    BytesLengthFourOrEight,
    SizeFourOrEight,
    TooManyBytes,
    ArgumentIsNamed,
    PositionalNamedPair,
    UnableToGetCurrentDate,
    DatetimeFormatInvalidComponent,
    DatetimeFormatInsufficientInformation,
    DatetimeFormatFailed,
    DatetimeParseUnclosedBracket,
    DatetimeParseInvalidComponentName,
    DatetimeParseInvalidModifier,
    DatetimeParseExpected,
    DatetimeParseMissingComponentName,
    DatetimeParseMissingRequiredModifier,
    DatetimeParseNotSupported,
    DatetimeParseFailed,
    UnknownSelectorKind,
    RegexSelectorEmpty,
    RegexMatchesEmpty,
    TextSelectorEmpty,
    OnlyElementFunctionsAsSelectors,
    BytesNotValidUtf8,
    BaseOnlyForIntegers,
    TryUnaryRepresentation,
    InvalidCodepoint,
    InvalidDecimal,
    FloatNotValidDecimal,
    InvalidDurationString,
    InvalidVersionString,
    TypeHasNoConstructor,
    ColorStringNonHexadecimal,
    ColorStringWrongLength,
    TryWritingWhiteOrLuma,
    Expected,
    ExpectedStartOrEnd,
    ExpectedExactlyOneCharacter,
    TypeHasNoMethod,
    ArrayIsEmpty,
    StringIsEmpty,
    SumOfEmptyArray,
    ProductOfEmptyArray,
    ArrayIndexOutOfBounds,
    ArrayIndexOutOfBoundsNoDefault,
    ByteIndexOutOfBounds,
    ByteIndexOutOfBoundsNoDefault,
    StringIndexOutOfBounds,
    StringIndexOutOfBoundsNoDefault,
    StringIndexNotCharBoundary,
    EndCountExclusive,
    CannotAdd,
    ValueTooLarge,
    ZipSecondArrayLength,
    ZipArrayLength,
    ExpectedPairsFound,
    ExpectedKeyStringFound,
    ExpectedPairLength,
    DictMissingKey,
    DictMissingKeyNoDefault,
    NoPositionalArgumentNoDefault,
    NoNamedArgumentNoDefault,
    CmykNoAlpha,
    SpotNoAlpha,
    CannotSaturateSpot,
    CannotDesaturateSpot,
    CannotSaturateGrayscale,
    CannotDesaturateGrayscale,
    TryUsingFallbackColor,
    TryConvertingToRgb,
    CannotConvertProcessToSpot,
    CannotConvertSpotToDifferentSpot,
    HueRotationUnsupported,
    MixWeightNeedsTwoColors,
    MixTooManyColorsHue,
    MixWeightsNotPositive,
    ExpectedColorOrPair,
    SpotTintNegative,
    SpotTintTooLarge,
    SpotWhereProcessRequired,
    GradientTwoStops,
    GradientOffsetAllOrNone,
    GradientOffsetsMonotonic,
    GradientFirstStopZero,
    GradientLastStopFull,
    GradientOffsetRange,
    GradientFocalRadius,
    GradientFocalCircle,
    TryFillingSingleColor,
    TryAddingOffsetToAllStops,
    TrySettingStopZero,
    TrySettingStopFull,
    TryFocalRadiusZero,
    TryFocalCenterAuto,
    FailedToParse,
    FailedToEncode,
    FileNotValidUtf8,
    DataNotValidUtf8,
    BytesNotValidUtf8At,
    MapKeyMustBeString,
    UnsupportedValue,
    UnsupportedYamlAlias,
    DelimiterNotAscii,
    UnsupportedNone,
    GradientSharpTwoStops,
    GradientSmoothnessRange,
    GradientRepeatOnce,
    DuplicateArgument,
    InvalidDelimiter,
    ExpectedDelimiterCount,
    LineEndsBeforeStart,
    CannotDrawHorizontalLine,
    CannotDrawVerticalLine,
    ExpectedSingleCodepointSymbol,
    MarkerArrayEmpty,
    ArrayTwoEntries,
    ExpectedTermItemOrArray,
    DocumentBundleOnly,
    TryEnablingBundleTarget,
    TrySetDocumentRule,
    PathContainsBackslash,
    UseForwardSlashes,
    PathEscapesBundleRoot,
    PathNoComponents,
    UrlMustNotBeEmpty,
    UnknownStyle,
    DocumentTitleNotSet,
    TrySetDocumentTitle,
    TryTitleBody,
    CannotBeConstructedManually,
    ExpectedOutlineEntry,
    ElementMustHaveLocation,
    TryShowRuleOutlineEntry,
    FootnoteEntryMustHaveLocation,
    TryQueryOrShowRuleFootnote,
    MustBeInOutline,
    TextNotLocatable,
    OutlineTargetUnsupported,
    GridHlineAsTableLine,
    GridVlineAsTableLine,
    GridHeaderAsTableHeader,
    GridFooterAsTableFooter,
    GridCellAsTableCell,
    MoreThanOneFooter,
    FooterMustEndAtLastRow,
    UniformLengthExpected,
    GridHeaderInGroup,
    TableHeaderInGroup,
    GridFooterInGroup,
    TableFooterInGroup,
    HeadingLevelTooLarge,
    AssertionFailed,
    AssertionFailedMessage,
    EqualityAssertionFailed,
    EqualityAssertionFailedMessage,
    InequalityAssertionFailed,
    InequalityAssertionFailedMessage,
    Panicked,
    PanickedWith,
    LabelNameEmpty,
    TryLabelFunction,
    InvalidSymbolModifier,
    DuplicateVariantModifier,
    ModifiersUnordered,
    DuplicateDefaultVariant,
    DuplicateVariant,
    VariantsOrderIrrelevant,
    TryLabelLiteral,
    NumeralSystemCannotRepresentZero,
    NumeralTooLarge,
    WillBecomeHardError,
    InvalidNumberingPattern,
    LimitValueInvalid,
    LengthMustBeNegativeOrZero,
    LengthMustBePositiveOrZero,
    RatioMustBePositive,
    PluginsUnsupported,
    ExpectedPluginFunction,
    ArrayTwoItems,
    ArrayAxesHint,
    TryLengthUnit,
    TilingGradientUnsupported,
    AngleMustBeFinite,
    TileSizeNonZero,
    TileSizeAbsolute,
    TileSpacingAbsolute,
    TileOffsetNotFontRelative,
    NamedArgumentUnsupported,
    ReplacePatternEmpty,
    InvalidMimeType,
    SymbolNotCallable,
    ExpectedTopBottomFound,
    UnknownImageFormat,
    ZeroSizedImage,
    PixelDataMismatch,
    PixelDimensionsTooLarge,
    ImageFormatMismatch,
    PdfImagesUnsupported,
    TilingTextFillUnsupported,
    TextDirectionHorizontal,
    TextPaintRelativeParent,
    TrySetRelativeAuto,
    FontWeightOutOfRange,
    FontFallbackEmpty,
    CoverageRegexSingleClass,
    CoverageRegexPerLetter,
    FontDictFamilyMissing,
    ArrayItemContainsComma,
    ArrayItemContainsSpace,
    ArrayAttrCommaSeparated,
    ArrayAttrSpaceSeparated,
    CssLengthsUnsupported,
    UseHtmlElemRawAttribute,
    SrcMustNotBeEmpty,
    SrcNoEdgeComma,
    WidthAndDensityExclusive,
    TagNameEmpty,
    AttributeNameEmpty,
    CharInvalidInTagName,
    CharInvalidInAttributeName,
    UnexpectedKey,
    UnexpectedKeyValid,
    NegativeUnsupported,
    ExpectedTopHorizonBottomFound,
    LayoutCalledIndirectly,
    MeasureCalledIndirectly,
    PlaceParentNeedsFloat,
    PlaceAutoNeedsFloat,
    TryPlaceFloat,
    MiterLimitInvalid,
    InsideOutsideExclusive,
    TableHlineAsGridLine,
    TableVlineAsGridLine,
    TableHeaderAsGridHeader,
    TableFooterAsGridFooter,
    TableCellAsGridCell,
    CurveUnknownSegmentKind,
    CurveNeedsSegment,
    CurveInfiniteSize,
    CurveSegmentPoints,
    CurveSegmentPoint,
    PolygonInfiniteSize,
    LineInfiniteLength,
    StackSpacingIsInfinite,
    CannotExpandIntoInfiniteWidth,
    GridInfiniteWidth,
    GridInfiniteHeight,
    LineDxDyConflict,
    UseInsertToAddValues,
    UnknownVariable,
    TrySpacesAroundMinus,
    TrySpacesAroundMinuses,
    CapturedReadOnlyFunction,
    CapturedReadOnlyContext,
    CannotMutateConstant,
    CannotMutateTemporary,
    CannotMutateFields,
    FieldsNotYetMutable,
    TryCreatingNewWithField,
    NoAccessibleFields,
    CannotDestructure,
    CannotDestructureValuesOf,
    CannotDestructureNamedFromArray,
    CannotDestructureUnnamedFromDict,
    CannotAssignToExpression,
    TooManyElementsToDestructure,
    NotEnoughElementsToDestructure,
    DestructureExpectsEmpty,
    DestructureExpectsOne,
    DestructureExpectsCount,
    DestructureExpectsAtLeastOne,
    DestructureExpectsAtLeast,
    CannotCallDictKeys,
    CannotCallNamedFields,
    NotValidMethodForType,
    NotValidMethodForElement,
    ElementHasNoMethod,
    TryCallStoredFunction,
    TryCallStoredFunctionMath,
    TryAddSpaceBeforeParens,
    TryAccessFieldRemovingArguments,
    TryAccessKeyRemovingArguments,
    TryAccessArgumentRemovingArguments,
    DictKeysNoMethodSyntax,
    NamedArgsNoMethodSyntax,
    CallingElementUnsupported,
    FieldFeatureNotEnabled,
    TryEnablingFeature,
    SeeCompilerFeatures,
    FieldNotKnownYet,
    FieldNotKnownYetNoDefault,
    ElementNoField,
    ElementNoFieldNoDefault,
    DoesNotContainField,
    TypeDoesNotContainField,
    TypeDoesNotContainFieldTicks,
    CannotAccessFieldsOnType,
    CannotAccessFieldsOnUserFunctions,
    FunctionNoField,
    ModuleNoItem,
    UnknownSymbolModifier,
    CannotSpread,
    CounterDisplaySpreadUnsupported,
    WhereOnlyOnElementFunctions,
    ElementWhereNoField,
    NotLocatable,
    LabelDoesNotExist,
    CannotConvertAlignmentToSide,
    LengthEmConversion,
    TryLengthToAbsolute,
    TryLengthAbsUnit,
    NamedArgSyntaxFunctionsOnly,
    SpreadArgSyntaxFunctionsOnly,
    NotAFunction,
    TryEscapeColon,
    TryAddSpaceAfterDots,
    ExpectedHorizontalAlignment,
    TryHashLiteral,
    NotAvailableInMath,
    TryHashCodeMode,
    TryStdModule,
    TrySpacedLetters,
    TryQuotedText,
    CyclicImport,
    CannotImportFromUserFunctions,
    UnnecessaryImportRename,
    ImportHasNoEffect,
    DynamicImportNeedsName,
    TryNameImportAs,
    InvalidModuleName,
    TryRenameImportAs,
    ImportFeatureNotEnabled,
    UnresolvedImport,
    CannotIncludeModule,
    TryIncludeModuleFile,
    CannotBreakOutsideLoop,
    CannotContinueOutsideLoop,
    CannotReturnOutsideFunction,
    InvalidParameterPattern,
    CannotSubtract,
    CannotMultiply,
    CannotDivide,
    CannotApplyBinary,
    CannotApplyUnaryPlus,
    CannotApplyUnaryMinus,
    CannotApplyUnary,
    CannotCompare,
    CannotCompareValues,
    CannotJoin,
    CannotDivideByZero,
    CannotRepeatArray,
    CannotRepeatString,
    ArrayIndexTooLarge,
    ResultOutOfRange,
    CannotDivideRelativeLengths,
    CannotDivideLengths,
    CannotAddTwoHorizontalAlignments,
    CannotAddTwoVerticalAlignments,
    CannotAddTwoBothAlignments,
    CannotAddHorizontalAndBoth,
    CannotAddVerticalAndBoth,
    VariableFeatureNotEnabled,
    CannotSpreadIntoArray,
    CannotSpreadIntoDictionary,
    TryAddColonForDictionary,
    ReturnDiscardsContent,
    TryOmitReturn,
    LinebreaksIgnoredInCells,
    LinebreaksIgnoredInElements,
    LinebreaksIgnoredInBranches,
    UseCommasForLines,
    StateCounterUpdatesNeedDocument,
    CannotLoopOver,
    LoopSeemsInfinite,
    EmptySourceFile,
    LabelNotAttached,
    ValueDidNotConverge,
    PageCounterDidNotConverge,
    ObservedValues,
    SeeStateConvergence,
    ShowRuleCycle,
    ShowRuleLoopRepeated,
    MaxShowRuleDepth,
    MaxGroupingDepth,
    MaybeShowRuleMatchesOwnOutput,
    MaybeTooDeeplyNested,
    ShowRuleRecursionCyclic,
    ShowRuleRecursionNonConvergent,
    UnsupportedShowSelectorKind,
    UnsupportedShowWhereBase,
    UnsupportedShowSelector,
    FontDictFieldsNamed,
    FontDictSpreadUnsupported,
    UnknownBibliographyFormat,
    FailedToLoadCslStyle,
    BibliographyEmptyKey,
    PageNumbersStartAtOne,
    PageRangeEmpty,
    PageRangeStartAfterEnd,
    PdfConflictingVersions,
    PdfMultipleArchival,
    PdfMultipleAccessibility,
    PdfNoOverlappingRange,
    PdfVersionOutOfRange,
    PdfRequiresVersion,
    PdfRequiresVersionBetween,
    ShowRuleLabelSelectorNeedsFunction,
    UnknownProperty,
    SetMathElementUnrecognized,
    SetMathElementUnrecognizedHint,
    SetMathParameterNoEffect,
    SetMathParameterNoEffectHint,
    ShowPageUnsupported,
    TryCustomizePagesSet,
    ShowParSetBlockNoEffect,
    TryParSpacing,
    ParagraphsNotBlocks,
    ShowRuleNeedsSelector,
    SetOnlyDirectlyInBlocks,
    ShowOnlyDirectlyInBlocks,
    OnlyElementFunctionsInSetRules,
    SetTargetUnsupported,
    SetTargetsSupportedHint,
    SetPropertyUnsupported,
    SetPropertySeeAdr,
    SetPropertiesNotCaptured,
    ParGlobalSelectionPartial,
    ParGlobalSelectionHint,
    SetPropertyNoEffect,
    SetDeclarationIgnored,
    TextFallbackSvgOnly,
    TextCostsPartial,
    TextCostsPartialHint,
    UnknownFontFamily,
    NoFontFound,
    FontNotDesignedForMath,
    RenderingMayBePoor,
    ExpectedLanguageCode,
    LangRegionSeparate,
    ExpectedRegionCode,
    ExpectedScriptCode,
    StylisticSetRange,
    FeaturesUseDictionary,
    MaxLayoutDepth,
    TryReduceLayoutNesting,
    MaxHtmlDepth,
    TryReduceHtmlNesting,
    MaxCallDepth,
    UnexpectedKeysValid,
    ExpectedTwoCharacters,
    ExpectedTwoCharactersFoundOne,
    ExpectedTwoQuotes,
    ExpectedTwoQuotesFoundOne,
    InvalidUnicodeCodepoint,
    DynamicElementUnknown,
    SourceSpansNotNumberable,
    BibliographyEntryMissing,
    FailedToDecodeImage,
    LabelOccursMultiple,
    FootnoteCannotReferenceItself,
    ReferencedElementShouldBeFootnote,
    CannotReferenceWithoutPageNumbering,
    TryEnablePageNumbering,
    CannotReferenceRaw,
    CannotReferenceEquationWithoutNumbering,
    TryEnableEquationNumbering,
    CannotReferenceText,
    CannotReferenceHeadingWithoutNumbering,
    TryEnableHeadingNumbering,
    CannotReferenceFigureWithoutNumbering,
    RepeatUnbounded,
    TileSizeZero,
    TrySettingTileSize,
    TileSpacingFinite,
    TileOffsetFinite,
    TileAngleFinite,
    TileSizeExplicit,
    TransformBothAuto,
    FigureSupplementRequired,
    FigureFloatPlacementVertical,
    PageConfigInContainer,
    DocumentRuleInContainer,
    PagebreakInContainer,
    TryColbreak,
    DocumentFormatOnlyInBundle,
    FormatRuleInContainer,
    InternalOptionExpected,
    InternalPdfStandardUnrecognized,
    InternalPdfStandardsConflict,
    TagPrintableAscii,
    TagInvalidCluster,
    TagLength,
    TagCharacterCount,
    TagSpacePadding,
    TagOccurredAt,
    CellConflictsWithHeader,
    TryMovingCellOrHeader,
    CellConflictsWithFooter,
    TryReducingRowspanOrMovingFooter,
    CellExpandsHeaderToNonEmptyRow,
    CellExpandsFooterToNonEmptyRow,
    TryMovingCellsToAvailableRows,
    CellPositionTooLarge,
    CellInvalidColumn,
    CellColspanExceeds,
    TryPlacingCellElsewhere,
    CellRowFull,
    TrySpecifyingCellOrder,
    SecondCellAtPosition,
    CellSpansPlacedCell,
    TrySpecifyingOrderOrSpan,
    HeaderLevelNotPositive,
    GridNeedsColumn,
    HLineInvalidRow,
    HLineBottomBorder,
    TryHLinePosition,
    VLineInvalidColumn,
    VLineEndBorder,
    TryVLinePosition,
    FigureCounterSnapshotUnverified,
    PageCounterSnapshotUnverified,
    PageRunningPlanUnverified,
    BundleTargetCountMismatch,
    ColumnSourceIndexInvalid,
    GridProjectionMismatch,
    GridCellSourceIndexOutside,
    GridProjectionInvalid,
    GridSourceOrderInvalid,
    MathCallbacksNeedEntrypoint,
    PageRunningNumberingInputInvalid,
    PageRunningContributionInvalid,
    PageRunningResolutionInvalid,
    TableHeaderReplayNeedsOccurrence,
    GeneratedWrapperEdgeInvalid,
    PlannedSourceChildMissing,
    PageTemplateBindingMissing,
    SourcePartRouteCountInvalid,
    SourcePartRouteInvalid,
    OrderedTableItemsNeedPreparation,
    SingletonColumnChildMissing,
    TableHeaderRangesInvalid,
    TableHeaderReplayNoScope,
    TableHeaderReplayFootprintChanged,
    TableHeaderGroupFragmented,
    PageOperatorMarkerNotCallable,
    PageContextTokenNotCallable,
    PreparedPageContextTokenNotCallable,
    PageRunningFrameRequired,
    PageRunningNoAllocationOwner,
    PageRunningFrameOtherArena,
    PageRunningRequestOwnershipInvalid,
    PageRunningTemplateOwnershipInvalid,
    ReferenceTokenNotCallable,
    ReferencePassthroughTokenNotCallable,
    ReferenceProducerInvalid,
    UnexpectedEndOfBlockComment,
    EscapeStarOrOpenComment,
    UnclosedUnicodeEscape,
    UnclosedRawText,
    LinkUnbalancedBrackets,
    LabelEmpty,
    UnclosedLabel,
    UnclosedString,
    CharNotValidInCode,
    StrNotValidInCode,
    PrecedingHashCodeMode,
    TryEscapingHash,
    AlreadyInCodeMode,
    TryRemovingHash,
    AndForLogicalAnd,
    OrForLogicalOr,
    NotForNegation,
    MeantNotEqual,
    NotEqualOperator,
    InvalidNumberSuffix,
    InvalidFloatingPointNumber,
    NumberCannotHaveSuffix,
    InvalidBaseNumber,
    ExpectedBinaryNumber,
    ExpectedOctalNumber,
    ExpectedHexadecimalNumber,
    IntegerInvalidBinaryDigits,
    IntegerInvalidOctalDigits,
    IntegerInvalidHexadecimalDigits,
    InvalidDigitSingle,
    InvalidDigitPair,
    InvalidDigitList,
    BaseAllowsDigits,
    FloatCouldApproximateInteger,
    TryAppendingDotForFloat,
    CannotWriteMinimumInteger,
    IntegersInitiallyPositive,
    TwoPow63DoesNotFitI64,
    TryWritingIntMin,
    TryUsingDecimalNumber,
    ExpectedThing,
    UnexpectedToken,
    KeywordNotIdentifier,
    UnclosedDelimiter,
    MaxParsingDepth,
    DuplicateKey,
    DuplicateParameter,
    DuplicateBinding,
    OnlyOneArgumentSink,
    OnlyOneDestructuringSink,
    BackslashEscapeRightBracket,
    LabelsOnlyInMarkup,
    WrapInMarkupBlock,
    NoSpacesBeforeArguments,
    DestructuringNeedsParens,
    NoTextWithinStars,
    NoTextWithinUnderscores,
    MultipleStarsNoEffect,
    MultipleUnderscoresNoEffect,
    AssetsOnlyInBundleTarget,
    HtmlExportRequiresFeatureFlag,
    HtmlExportUnderDevelopment,
    SeeIssueForMoreInformation,
    HtmlExportRequiresFeatureEnabled,
    EnableBundleAndHtmlFeatures,
    BundleExportRequiresFeatureFlag,
    BundleExportExperimental,
    NotAllowedAtBundleTopLevel,
    TryWrappingInDocument,
    PathOccursMultipleTimesInBundle,
    PageSetRuleIgnoredInHtml,
    HeadingTransformedToDiv,
    HtmlOnlySupportsH1ToH6,
    RestructureDeepHeadings,
    UnknownDocumentFormat,
    TrySpecifyingFormat,
    CannotEnableTaggedPdfWithPageRange,
    PageRangeDisablesPdfTagging,
    ResultingPdfInaccessible,
    SetPdfTaggedFalseToSilence,
    CannotDisableTaggingForStandard,
    PagesImplyTaggedFalse,
    PdfUa1MissingDocumentTitle,
    PdfUa1MissingAltText,
    SpotColorantDistinctFallbacks,
    DefineSpotColorantOnce,
    CiteWithoutBibliography,
    CiteKeyNotInBibliography,
    CiteKeyNotInAnyBibliography,
    AddAltTextHint,
    AttachedFileTwice,
    HtmlElementMustBeOnly,
    HtmlVoidElementsNoChildren,
    HtmlRawTextNonTextChildren,
    DocumentDidNotConverge,
    SeeAdditionalWarning,
    SeeAdditionalWarnings,
    SeeConvergenceHelp,
    MakeDepsDeprecated,
    PagesImplyUntagged,
    AddPdfTaggedFalseToSilence,
    CannotExportMultipleImagesToStdout,
    CannotExportMultipleImagesWithoutTemplate,
    ContextualStabilityUnverified,
    HtmlFrameUnsupportedContent,
    HtmlFrameMustBeResolved,
    HtmlExportUnsupportedContent,
    HtmlContextualExpansionUnresolved,
    LegacyCertificateUsedExternalWorld,
    SourcePlanUnexpectedDiagnostics,
    LayoutDidNotConvergeBeforeCallbacks,
    LayoutCallbacksDidNotConverge,
    FailedToPrepareSvgPdf,
    UnknownImageFormatOmitted,
    VariableFontRequiresInstancing,
    VariableFontInstancingFailed,
    FootnoteBodyExceedsHeight,
    SvgForeignObjectUnsupported,
    BundleRealizedPagesExceedStore,
    BundleRealizedPagesMismatch,
    BundleRealizedPagesMismatchAtOffset,
    MissingRealizedLogicalPageNumber,
    MissingRealizedPageNumberingSpan,
    MissingRealizedPageSupplement,
    MissingRealizedBundlePageStore,
    BundlePageOffsetOverflow,
    BundlePageOffsetExceedsStore,
    BundlePageStoreMismatch,
    ImageDocumentNeedsOnePage,
    FileNotFound,
    FileAccessDenied,
    FileIsDirectory,
    FileNotSource,
    FileInvalidUtf8,
    FailedToLoadFile,
    FailedToLoadFileWith,
    CannotAccessFileSystem,
    PathEscapesRoot,
    PathBackslash,
    PathEscapesSandbox,
    CurrentFileOutsideSandbox,
    CurrentFileInvalidVirtualPath,
    InvalidRootVirtualPath,
    PackageRootNotFound,
    WorldReadUnsupported,
    WorldIncludeUnsupported,
    WorldPackagesUnsupported,
    PackageNotFound,
    PackageVersionNotFound,
    FailedToDownloadPackage,
    FailedToDownloadPackageIo,
    FailedToDownloadPackageIndex,
    FailedToReadPackageIndex,
    PackageIndexInvalid,
    CustomCaUnreadable,
    CustomCaEmpty,
    CustomCaInvalidPem,
    CustomCaNoCertificates,
    CustomCaInvalid,
    PackageManifestMalformed,
    MissingField,
    FailedToLoadWasmModule,
    PluginMissingMemory,
    PluginFunctionNotFound,
    PluginParamNotI32,
    PluginResultNotOneI32,
    PluginTakesOneArgumentOneGiven,
    PluginTakesOneArgumentManyGiven,
    PluginTakesManyArgumentsOneGiven,
    PluginTakesManyArgumentsManyGiven,
    PluginPanicked,
    PluginOutOfBounds,
    PluginErroredWith,
    PluginErroredNoMessage,
    PluginProtocolViolated,
    PluginModuleNotFound,
    DestinationAlreadyExists,
    TemplateManifestUnreadable,
    TemplateManifestInvalid,
    TemplateSectionMissing,
    TemplatePackageInaccessible,
    TemplatePathMissing,
    TemplatePathEscapes,
    TemplateEntrypointMissing,
    TemplateEntrypointEscapes,
    DestinationParentMissing,
    DestinationNeedsName,
    FailedToCreateStaging,
    FailedToFinalizeProject,
    PackageCacheUnavailable,
    PackageDataUnavailable,
    ManifestNoPackageSection,
    TemplateIdentityMismatch,
    TemplateFieldMissing,
    TemplateFieldNotRelative,
    FailedToReadTemplate,
    FailedToInspectTemplate,
    TemplateHasSymlink,
    FailedToCreateTemplateDirectory,
    FailedToCopyTemplateFile,
    MainFileNotFound,
    RootDirectoryNotFound,
    SourceOutsideRoot,
    IoError,
    InputFileNotFound,
    InputPathNeedsFileName,
    CannotWriteBundleToStdout,
    CannotEnablePdfTagsWithPageRange,
    CannotDisablePdfTagsForStandard,
    PagesImplyPdfTaggedFalse,
    FailedToReadStdin,
    FileWithoutExtensionHint,
    FailedToAcquireMetadata,
    FailedToAcquireDiagnosticMetadata,
    FailedToWriteOutput,
    FailedToWriteTimings,
    FailedToWriteDependencies,
    HtmlBehaviourMayChange,
    DoNotRelyOnProduction,
    EvalInSupportsOnlyPaged,
    FailedToDetermineCwd,
    FailedToAcquireCwd,
    FailedToAcquireExpressionSource,
    FailedToWriteEvalOutput,
    FailedToWriteQueryOutput,
    FailedToWriteFontList,
    FailedToWriteInfo,
    FailedToSerializeInfo,
    FailedToWriteCompletions,
    UnknownRuntimeFeature,
    QueryDeprecated,
    UseCommandInstead,
    FailedToEvaluateSelector,
    QueryTextNotLocatable,
    QueryResultNotArray,
    CannotPrintInRawFormat,
    RawFormatOnlyStringsAndBytes,
    ExpectedExactlyOneElement,
    NoSuchFieldForElement,
    FailedToSerializeResult,
    WatchRequiresFileOutput,
    FailedToStartLocalServer,
    FailedToFinalizeWatchDependencies,
    FailedToReplaceAtomically,
    FailedToDiscardWatchStaging,
    PageRangeNeedsBound,
    PageRangeEndBeforeStart,
    PageRangeSingleHyphen,
    InvalidPageNumber,
    InvalidDocumentId,
    InvalidInputEntry,
    FileLockPoisoned,
    SourceSpansNotNumbered,
    FileIdCounterExhausted,
    SvgPreparationUnavailable,
    SvgResourceDiagnosticsUnavailable,
    SvgPreparedTooLarge,
    SvgTooLarge,
    SvgInvalidSvgz,
    SvgDecompressedTooLarge,
    SvgRecursionLimit,
    SvgAggregateLimit,
    SvgInvalidUtf8,
    SvgInvalidXml,
    SvgRootNotSvg,
    SvgExternalUrlUnsupported,
    SvgResourceNoParent,
    SvgInvalidResourcePath,
    SvgCyclicResource,
    SvgInvalid,
    SvgResourceTooLarge,
    SvgUnsupportedImageResource,
    ErrorsJoined,
    PackageSpecMissingAt,
    PackageSpecMissingNamespace,
    PackageSpecInvalidNamespace,
    PackageSpecMissingName,
    PackageSpecInvalidName,
    PackageSpecMissingVersion,
    PackageVersionMissingComponent,
    PackageVersionInvalidComponent,
    PackageVersionUnexpectedComponent,
    VersionComponentOutOfBounds,
    CannotOutline,
    SymbolDeprecated,
    BibtexUnexpectedContent,
    BibtexExpectedEntryType,
    BibtexUnsupportedEntryType,
    BibtexExpectedFieldSeparator,
    BibtexExpectedKey,
    BibtexExpectedFieldName,
    BibtexValueEndedEarly,
    BibtexInvalidValue,
    BibtexUnclosedBrace,
    BibtexUnclosedQuote,
    BibtexMissingField,
    BibtexInvalidYear,
    BibtexExpectedCharEnd,
    BibtexExpectedCharFound,
    ImageWebpBufferTooLarge,
    ImageInvalidWebpRgbaBuffer,
    ImageInvalidWebpRgbBuffer,
    SvgPdfObjectIdLimit,
    SvgPdfNoRootObject,
    SvgPdfUnresolvedResource,
    SvgPdfXrefMissing,
    SvgPdfXrefOffsetMissing,
    SvgPdfXrefOutOfRange,
    SvgBackendXrefUnsupported,
    SvgBackendXrefSubsectionInvalid,
    SvgBackendXrefTruncated,
    SvgBackendXrefEntryInvalid,
    SvgBackendObjectBoundaryInvalid,
    SvgBackendObjectHeaderInvalid,
    SvgBackendObjectEndInvalid,
    SvgPdfResourceCountMismatch,
    CsvUnequalLengths,
    DetailAtPosition,
    DetailInFile,
    DetailInFileAt,
    JoinedMessages,
    FigureParentNeedsFloat,
    TryFigureFloat,
}

/// A typed argument of a [`Message`] (ADR-0133).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MessageArg {
    /// An identifier such as a parameter or field name.
    Name(String),
    /// A language type name such as `integer`.
    Type(String),
    /// A list of accepted types or quoted literals, rendered as a language list.
    Types(Vec<String>),
    /// A value's repr.
    Repr(String),
    /// A number.
    Int(i64),
    /// Source text quoted verbatim.
    Text(String),
    /// A list of words, each quoted with `"` and joined with the locale's "and".
    QuotedAnd(Vec<String>),
    /// Text from outside the compiler, shown verbatim and never translated.
    External(String),
    /// Another message, rendered in the same locale inside this one (for
    /// example the reason a file failed to load).
    Nested(Box<Message>),
    /// Several messages, each rendered in the same locale and joined with
    /// `, ` (for example the errors of a failed selector).
    Joined(Vec<Message>),
}

/// A diagnostic message as a key and its arguments; L2 renders the text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Message {
    /// Which message.
    pub key: MessageKey,
    /// The arguments, by position.
    pub args: Vec<MessageArg>,
}

/// The message as `Key(arg, ...)` for the tests of L1; see
/// [`Message::debug_description`].
#[cfg(test)]
impl std::fmt::Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.debug_description())
    }
}

impl Message {
    /// The message as `Key(arg, ...)`, without a locale, for debug output
    /// (the syntax tree's `Debug`) and tests. Lists of types are joined with
    /// `|` and lists of quoted words with `&`. This is not the user's text: L2
    /// renders it, so `Message` has no `Display` outside tests and a
    /// `to_string()` cannot leak a key name into production output.
    pub fn debug_description(&self) -> String {
        let mut out = self.key.name().to_string();
        if self.args.is_empty() {
            return out;
        }
        let args: Vec<String> = self
            .args
            .iter()
            .map(|arg| match arg {
                MessageArg::Name(text)
                | MessageArg::Type(text)
                | MessageArg::Repr(text)
                | MessageArg::Text(text)
                | MessageArg::External(text) => text.clone(),
                MessageArg::Nested(message) => message.debug_description(),
                MessageArg::Joined(messages) => messages
                    .iter()
                    .map(Message::debug_description)
                    .collect::<Vec<_>>()
                    .join(", "),
                MessageArg::Types(items) => items.join("|"),
                MessageArg::QuotedAnd(items) => items.join("&"),
                MessageArg::Int(number) => number.to_string(),
            })
            .collect();
        out.push('(');
        out.push_str(&args.join(", "));
        out.push(')');
        out
    }

    /// A message of `key` with `args`.
    pub fn new(key: MessageKey, args: Vec<MessageArg>) -> Self {
        Self { key, args }
    }

    /// This message as the argument of another one: a message made only of
    /// external text stays `External` (verbatim), any other is `Nested`.
    pub fn into_arg(self) -> MessageArg {
        if self.key == MessageKey::External {
            if let [MessageArg::External(text)] = self.args.as_slice() {
                return MessageArg::External(text.clone());
            }
        }
        MessageArg::Nested(Box::new(self))
    }

    /// A message of `key` without arguments.
    pub fn plain(key: MessageKey) -> Self {
        Self { key, args: Vec::new() }
    }

    /// A message of text from outside the compiler's catalog, shown verbatim
    /// (`External`): a plugin's error, a user's `panic` payload, or a
    /// library's or the OS's own text. The compiler's own text needs a key
    /// (the `check_message_keys.py` gate rejects a literal here in L3 and L4).
    pub fn external(text: impl Into<String>) -> Self {
        Self {
            key: MessageKey::External,
            args: vec![MessageArg::External(text.into())],
        }
    }
}

/// Diagnóstico emitido pelo compilador Typst.
///
/// Migrado de `typst-library/src/diag.rs`. Substituições aplicadas:
/// - `EcoString` → `String` (ADR-0015)
/// - `EcoVec` → `Vec` (ADR-0015)
///
/// The message and the hints are keyed [`Message`]s (ADR-0133); L2 renders them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SourceDiagnostic {
    /// Severidade do diagnóstico.
    pub severity: Severity,
    /// Span do nó relevante no código fonte.
    pub span: Span,
    /// The message: a key and its arguments (ADR-0133).
    pub message: Message,
    /// Additional hints for the user, in display order (ADR-0133).
    pub hints: Vec<Message>,
    /// Stack trace de chamadas que levaram ao problema.
    pub trace: Vec<Spanned<Tracepoint>>,
}

impl SourceDiagnostic {
    /// An error with `message` (ADR-0133).
    pub fn error(span: Span, message: Message) -> Self {
        Self {
            severity: Severity::Error,
            span,
            message,
            hints: vec![],
            trace: vec![],
        }
    }

    /// A warning with `message` (ADR-0133).
    pub fn warning(span: Span, message: Message) -> Self {
        Self {
            severity: Severity::Warning,
            span,
            message,
            hints: vec![],
            trace: vec![],
        }
    }

    /// Adds a hint (ADR-0133).
    pub fn with_hint(mut self, hint: Message) -> Self {
        self.hints.push(hint);
        self
    }
}

/// A diagnostic's message as `Key(arg, ...)` (ADR-0133); lists of types are
/// joined with `|`. For tests of L1, which has no renderer.
#[cfg(test)]
pub(crate) fn described(d: &SourceDiagnostic) -> String {
    d.message.to_string()
}

#[cfg(test)]
impl SourceDiagnostic {
    /// The message as `Key(arg, ...)`, for tests of L1.
    pub(crate) fn described(&self) -> String {
        described(self)
    }

    /// The hints as `Key(arg, ...)`, for tests of L1.
    pub(crate) fn described_hints(&self) -> Vec<String> {
        self.hints.iter().map(Message::to_string).collect()
    }
}

/// A message equals its `Key(arg, ...)` description, for tests of L1.
#[cfg(test)]
impl PartialEq<&str> for Message {
    fn eq(&self, other: &&str) -> bool {
        let described = self.to_string();
        described == *other
    }
}

/// Resultado de uma operação do compilador Typst.
///
/// `EcoVec<SourceDiagnostic>` substituído por `Vec<SourceDiagnostic>` (ADR-0015).
pub type SourceResult<T> = Result<T, Vec<SourceDiagnostic>>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::span::Span;

    fn missing(name: &str) -> Message {
        Message::new(MessageKey::MissingArgument, vec![MessageArg::Name(name.into())])
    }

    #[test]
    fn error_construtor() {
        let d = SourceDiagnostic::error(Span::detached(), missing("value"));
        assert_eq!(d.severity, Severity::Error);
        assert_eq!(d.message, missing("value"));
        assert_eq!(d.described(), "MissingArgument(value)");
        assert!(d.hints.is_empty());
        assert!(d.trace.is_empty());
    }

    #[test]
    fn warning_construtor() {
        let d = SourceDiagnostic::warning(Span::detached(), missing("value"));
        assert_eq!(d.severity, Severity::Warning);
        assert_eq!(d.message, missing("value"));
    }

    #[test]
    fn external_message_carries_text_verbatim() {
        let m = Message::external("from a plugin");
        assert_eq!(m.key, MessageKey::External);
        assert_eq!(m.args, vec![MessageArg::External("from a plugin".into())]);
        assert_eq!(m, "External(from a plugin)");
    }

    #[test]
    fn message_key_names_match_all() {
        assert_eq!(MessageKey::MissingArgument.name(), "MissingArgument");
        let mut names: Vec<_> = MessageKey::ALL.iter().map(|k| k.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), MessageKey::ALL.len());
    }

    #[test]
    fn with_hint() {
        let d = SourceDiagnostic::error(Span::detached(), missing("e"))
            .with_hint(Message::plain(MessageKey::TryUsingFloat));
        assert_eq!(d.hints, vec![Message::plain(MessageKey::TryUsingFloat)]);
    }

    #[test]
    fn with_multiple_hints() {
        let d = SourceDiagnostic::error(Span::detached(), missing("e"))
            .with_hint(Message::plain(MessageKey::TryUsingFloat))
            .with_hint(Message::new(
                MessageKey::TryRemovingName,
                vec![MessageArg::Name("x".into())],
            ));
        assert_eq!(d.described_hints(), vec!["TryUsingFloat", "TryRemovingName(x)"]);
    }

    #[test]
    fn source_result_ok() {
        // Usa função para evitar clippy::unnecessary_literal_unwrap
        fn make_ok() -> SourceResult<u32> {
            Ok(42)
        }
        let r = make_ok();
        assert!(r.is_ok());
        assert_eq!(r.unwrap(), 42);
    }

    #[test]
    fn source_result_err() {
        // Usa função para evitar clippy::unnecessary_literal_unwrap
        fn make_err() -> SourceResult<u32> {
            Err(vec![SourceDiagnostic::error(Span::detached(), missing("e"))])
        }
        let r = make_err();
        assert!(r.is_err());
        let diags = r.unwrap_err();
        assert_eq!(diags.len(), 1);
    }

    #[test]
    fn tracepoint_variants_exist() {
        // Contrato correcto — todas as variantes reais de Tracepoint existem
        let _ = Tracepoint::Call(None);
        let _ = Tracepoint::Call(Some("foo".into()));
        let _ = Tracepoint::Show("bar".into());
        let _ = Tracepoint::Import("mod".into());
        let _ = Tracepoint::Include("file".into());
    }
}
