//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/source_result.md
//! @prompt-hash 1e0b4a44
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
    ($($(#[$doc:meta])* $key:ident),* $(,)?) => {
        /// The identity of one diagnostic message of the language (ADR-0133).
        ///
        /// A closed set: L2 owns the text of each key, per locale.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum MessageKey {
            $($(#[$doc])* $key,)*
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
    /// `missing argument: {0}`.
    MissingArgument,
    /// `unexpected argument`.
    UnexpectedArgument,
    /// `unexpected argument: {0}`.
    UnexpectedNamedArgument,
    /// ``the argument `{0}` is positional``.
    PositionalNamed,
    /// Hint: ``try removing `{0}:` ``.
    TryRemovingName,
    /// `expected {0}, found {1}`.
    ExpectedFound,
    /// `integer value is too large`.
    IntegerTooLarge,
    /// `integer value is too small`.
    IntegerTooSmall,
    /// Hint: `value does not fit into a signed 64-bit integer`.
    ValueDoesNotFitI64,
    /// Hint: `try using a floating point number`.
    TryUsingFloat,
    /// `string must not be empty`.
    StringMustNotBeEmpty,
    /// `string contains invalid digits`.
    StringInvalidDigits,
    /// `string contains invalid digits for a base {0} integer`.
    StringInvalidDigitsBase,
    /// `base is only supported for strings`.
    BaseOnlyForStrings,
    /// `base must be between {0} and {1}`.
    BaseOutOfRange,
    /// `number too large`.
    NumberTooLarge,
    /// `invalid float: {0}`.
    InvalidFloat,
    /// `number must not be zero`.
    NumberMustNotBeZero,
    /// Crystalline-only: text that comes from outside the compiler (a helper that still returns text, a third-party error), shown verbatim and never translated.
    /// `{0}`.
    External,
    /// `the result is too large`.
    ResultTooLarge,
    /// `the result is not a real number`.
    ResultNotReal,
    /// `number must be at least zero`.
    NumberMustBeAtLeastZero,
    /// `number must be positive`.
    NumberMustBePositive,
    /// `number must be between {0} and {1}`.
    NumberOutOfRange,
    /// `ratio must be between 0% and 100%`.
    RatioOutOfRange,
    /// `cannot take absolute value of this length`.
    CannotTakeAbsoluteLength,
    /// `expected at least one value`.
    ExpectedAtLeastOneValue,
    /// `max must be greater than or equal to min`.
    MaxLessThanMin,
    /// Crystalline-only: the language does not reject a NaN bound.
    /// `min must not be NaN`.
    MinMustNotBeNaN,
    /// Crystalline-only: the language does not reject a NaN bound.
    /// `max must not be NaN`.
    MaxMustNotBeNaN,
    /// `value must be greater than or equal to 1`.
    ValueAtLeastOne,
    /// `value must be between -1 and 1 (exclusive)`.
    ValueBetweenExclusive,
    /// `value must be between -1 and 1`.
    ValueBetween,
    /// `value must be strictly positive`.
    ValueMustBePositive,
    /// `exponent may not be infinite, subnormal, or NaN`.
    ExponentNotNormal,
    /// `exponent is too large`.
    ExponentTooLarge,
    /// `base may not be zero, NaN, infinite, or subnormal`.
    BaseNotNormal,
    /// `divisor must not be zero`.
    DivisorMustNotBeZero,
    /// `dividend too small compared to divisor`.
    DividendTooSmall,
    /// `p must be greater than zero`.
    PMustBeGreaterThanZero,
    /// `cannot apply this operation to a decimal and a float`.
    CannotApplyDecimalFloat,
    /// ``if loss of precision is acceptable, explicitly cast the decimal to a float with `float(value)` ``.
    TryCastingDecimalToFloat,
    /// `zero to the power of zero is undefined`.
    ZeroPowZero,
    /// `cannot take square root of negative number`.
    CannotTakeSquareRootOfNegative,
    /// `cannot take the 0th root of a number`.
    CannotTakeZerothRoot,
    /// `negative numbers do not have a real nth root when n is even`.
    NoRealEvenRootOfNegative,
    /// `can only be used when context is known`.
    ContextRequired,
    /// ``try wrapping this in a `context` expression``.
    TryWrappingInContext,
    /// ``the `context` expression should wrap everything that depends on this function``.
    ContextShouldWrapDependents,
    /// `expected element`.
    ExpectedElement,
    /// Crystalline-only: a counter keyed by a label, location or regex selector is not modelled.
    /// `counter does not support this kind of selector`.
    CounterSelectorUnsupported,
    /// Crystalline-only: an empty `and`/`or` selector has no counter key.
    /// `counter selector must not be empty`.
    CounterSelectorEmpty,
    /// `selector does not match any element`.
    SelectorMatchesNothing,
    /// `selector matches multiple elements`.
    SelectorMatchesMultiple,
    /// `expected at least one variant`.
    ExpectedAtLeastOneVariant,
    /// `invalid variant value: {0}`.
    InvalidVariantValue,
    /// `variant value must be exactly one grapheme cluster`.
    VariantValueOneGrapheme,
    /// `variant array must contain exactly two entries`.
    VariantArrayTwoEntries,
    /// `time is invalid`.
    TimeInvalid,
    /// `time is incomplete`.
    TimeIncomplete,
    /// `month is invalid`.
    MonthInvalid,
    /// `date is invalid`.
    DateInvalid,
    /// `date is incomplete`.
    DateIncomplete,
    /// `at least one of date or time must be fully specified`.
    DateOrTimeMustBeComplete,
    /// ``add the `{0}` argument to get a valid time``.
    AddTimeArguments1,
    /// ``add the `{0}` and `{1}` arguments to get a valid time``.
    AddTimeArguments2,
    /// ``add the `{0}`, `{1}`, and `{2}` arguments to get a valid time``.
    AddTimeArguments3,
    /// ``add the `{0}` argument to get a valid date``.
    AddDateArguments1,
    /// ``add the `{0}` and `{1}` arguments to get a valid date``.
    AddDateArguments2,
    /// ``add the `{0}`, `{1}`, and `{2}` arguments to get a valid date``.
    AddDateArguments3,
    /// Crystalline-only: a color that has no conversion to the requested space.
    /// `cannot convert color`.
    CannotConvertColor,
    /// `expected "big" or "little"`.
    ExpectedEndian,
    /// `expected "big" or "little", found {0}`.
    ExpectedEndianFound,
    /// `bytes must have a length of 4 or 8`.
    BytesLengthFourOrEight,
    /// `size must be either 4 or 8`.
    SizeFourOrEight,
    /// `too many bytes to convert to a 64 bit number`.
    TooManyBytes,
    /// ``the argument `{0}` is named``.
    ArgumentIsNamed,
    /// ``the arguments `{0}` and `{1}` are positional``.
    PositionalNamedPair,
    /// `unable to get the current date`.
    UnableToGetCurrentDate,
    /// `invalid component '{0}'`.
    DatetimeFormatInvalidComponent,
    /// `failed to format datetime (insufficient information)`.
    DatetimeFormatInsufficientInformation,
    /// `failed to format datetime in the requested format ({0})`.
    DatetimeFormatFailed,
    /// `missing closing bracket for bracket at index {0}`.
    DatetimeParseUnclosedBracket,
    /// `invalid component name '{0}' at index {1}`.
    DatetimeParseInvalidComponentName,
    /// `invalid modifier '{0}' at index {1}`.
    DatetimeParseInvalidModifier,
    /// `expected {0} at index {1}`.
    DatetimeParseExpected,
    /// `expected component name at index {0}`.
    DatetimeParseMissingComponentName,
    /// `missing required modifier {0} for component at index {1}`.
    DatetimeParseMissingRequiredModifier,
    /// `{0} is not supported in {1} at index {2}`.
    DatetimeParseNotSupported,
    /// `failed to parse datetime format ({0})`.
    DatetimeParseFailed,
    /// Crystalline-only: a string selector is read as an element kind name.
    /// `unknown selector kind: {0}`.
    UnknownSelectorKind,
    /// `regex selector is empty`.
    RegexSelectorEmpty,
    /// `regex matches empty text`.
    RegexMatchesEmpty,
    /// `text selector is empty`.
    TextSelectorEmpty,
    /// `only element functions can be used as selectors`.
    OnlyElementFunctionsAsSelectors,
    /// `bytes are not valid UTF-8`.
    BytesNotValidUtf8,
    /// `base is only supported for integers`.
    BaseOnlyForIntegers,
    /// ``generate a unary representation with `"1" * {0}` ``.
    TryUnaryRepresentation,
    /// `{0} is not a valid codepoint`.
    InvalidCodepoint,
    /// `invalid decimal: {0}`.
    InvalidDecimal,
    /// Crystalline-only: the string form `duration("1h30m")` is a crystalline extension.
    /// `invalid duration string: {0}`.
    InvalidDurationString,
    /// Crystalline-only: the string form `version("1.2.3")` is a crystalline extension.
    /// `invalid version string: {0}`.
    InvalidVersionString,
    /// `type {0} does not have a constructor`.
    TypeHasNoConstructor,
    /// `color string contains non-hexadecimal letters`.
    ColorStringNonHexadecimal,
    /// `color string has wrong length`.
    ColorStringWrongLength,
    /// ``try writing `white` or `luma(100%)` ``.
    TryWritingWhiteOrLuma,
    /// `expected {0}`.
    Expected,
    /// ``expected either `start` or `end```.
    ExpectedStartOrEnd,
    /// `expected exactly one character`.
    ExpectedExactlyOneCharacter,
    /// ``type {0} has no method `{1}```.
    TypeHasNoMethod,
    /// `array is empty`.
    ArrayIsEmpty,
    /// `string is empty`.
    StringIsEmpty,
    /// `cannot calculate sum of empty array with no default`.
    SumOfEmptyArray,
    /// `cannot calculate product of empty array with no default`.
    ProductOfEmptyArray,
    /// `array index out of bounds (index: {0}, len: {1})`.
    ArrayIndexOutOfBounds,
    /// `array index out of bounds (index: {0}, len: {1}) and no default value was specified`.
    ArrayIndexOutOfBoundsNoDefault,
    /// `byte index out of bounds (index: {0}, len: {1})`.
    ByteIndexOutOfBounds,
    /// `byte index out of bounds (index: {0}, len: {1}) and no default value was specified`.
    ByteIndexOutOfBoundsNoDefault,
    /// `string index out of bounds (index: {0}, len: {1})`.
    StringIndexOutOfBounds,
    /// `no default value was specified and string index out of bounds (index: {0}, len: {1})`.
    StringIndexOutOfBoundsNoDefault,
    /// `string index {0} is not a character boundary`.
    StringIndexNotCharBoundary,
    /// ```end` and `count` are mutually exclusive``.
    EndCountExclusive,
    /// `cannot add {0} and {1}`.
    CannotAdd,
    /// `value is too large`.
    ValueTooLarge,
    /// `second array has different length ({0}) from first array ({1})`.
    ZipSecondArrayLength,
    /// `array has different length ({0}) from first array ({1})`.
    ZipArrayLength,
    /// `expected (str, any) pairs, found {0}`.
    ExpectedPairsFound,
    /// `expected key of type string, found {0}`.
    ExpectedKeyStringFound,
    /// `expected pairs of length 2, found length {0}`.
    ExpectedPairLength,
    /// `dictionary does not contain key {0}`.
    DictMissingKey,
    /// `dictionary does not contain key {0} and no default value was specified`.
    DictMissingKeyNoDefault,
    /// `no positional argument at index {0} and no default value was specified`.
    NoPositionalArgumentNoDefault,
    /// `no named argument {0} and no default value was specified`.
    NoNamedArgumentNoDefault,
    /// `CMYK does not have an alpha component`.
    CmykNoAlpha,
    /// Crystalline-only: the language has no `transparentize` method on spot colors.
    /// `spot colors do not have an alpha component`.
    SpotNoAlpha,
    /// `cannot saturate spot color`.
    CannotSaturateSpot,
    /// `cannot desaturate spot color`.
    CannotDesaturateSpot,
    /// `cannot saturate grayscale color`.
    CannotSaturateGrayscale,
    /// `cannot desaturate grayscale color`.
    CannotDesaturateGrayscale,
    /// `try using the fallback color instead`.
    TryUsingFallbackColor,
    /// `try converting your color to RGB first`.
    TryConvertingToRgb,
    /// `cannot convert process color to spot colorant space`.
    CannotConvertProcessToSpot,
    /// `cannot convert spot color to different spot colorant`.
    CannotConvertSpotToDifferentSpot,
    /// Crystalline-only: the language lists the valid spaces instead.
    /// `this color space does not support hue rotation`.
    HueRotationUnsupported,
    /// Crystalline-only: the language has no `weight` argument on `color.mix`.
    /// ```color.mix(weight:)` needs exactly two colors without weights``.
    MixWeightNeedsTwoColors,
    /// `cannot mix more than two colors in a hue-based space`.
    MixTooManyColorsHue,
    /// `sum of weights must be positive`.
    MixWeightsNotPositive,
    /// `expected a color or color-weight pair`.
    ExpectedColorOrPair,
    /// `spot color tint must be positive`.
    SpotTintNegative,
    /// `spot color tint must not exceed 100%`.
    SpotTintTooLarge,
    /// `spot color found where process color is required`.
    SpotWhereProcessRequired,
    /// `a gradient must have at least two stops`.
    GradientTwoStops,
    /// `either all stops must have an offset or none of them can`.
    GradientOffsetAllOrNone,
    /// `offsets must be in monotonic order`.
    GradientOffsetsMonotonic,
    /// `first stop must have an offset of 0`.
    GradientFirstStopZero,
    /// `last stop must have an offset of 100%`.
    GradientLastStopFull,
    /// `offset must be between 0 and 1`.
    GradientOffsetRange,
    /// `the focal radius must be smaller than the end radius`.
    GradientFocalRadius,
    /// `the focal circle must be inside of the end circle`.
    GradientFocalCircle,
    /// `try filling the shape with a single color instead`.
    TryFillingSingleColor,
    /// `try adding an offset to all stops`.
    TryAddingOffsetToAllStops,
    /// ``try setting this stop to `0%```.
    TrySettingStopZero,
    /// ``try setting this stop to `100%```.
    TrySettingStopFull,
    /// ``try using a focal radius of `0%` instead``.
    TryFocalRadiusZero,
    /// ``try using a focal center of `auto` instead``.
    TryFocalCenterAuto,
    /// `failed to parse {0} ({1})`.
    FailedToParse,
    /// `failed to encode value as {0} ({1})`.
    FailedToEncode,
    /// `failed to convert to string (file is not valid UTF-8 in {0}:{1}:{2})`.
    FileNotValidUtf8,
    /// Crystalline-only: the decoder gets bytes without their file position.
    /// `failed to convert to string (data is not valid UTF-8)`.
    DataNotValidUtf8,
    /// Crystalline-only: a data map with a non-string key is not modelled.
    /// `map keys must be strings`.
    MapKeyMustBeString,
    /// Crystalline-only: a data value the decoder does not model.
    /// `unsupported value`.
    UnsupportedValue,
    /// Crystalline-only: YAML aliases and anchors are not modelled.
    /// `YAML aliases and anchors are not supported`.
    UnsupportedYamlAlias,
    /// `delimiter must be an ASCII character`.
    DelimiterNotAscii,
    /// Crystalline-only: TOML cannot represent `none`.
    /// `failed to encode value as TOML (unsupported None value)`.
    UnsupportedNone,
    /// `sharp gradients must have at least two stops`.
    GradientSharpTwoStops,
    /// `smoothness must be between 0 and 1`.
    GradientSmoothnessRange,
    /// `must repeat at least once`.
    GradientRepeatOnce,
    /// `duplicate argument: {0}`.
    DuplicateArgument,
    /// `invalid delimiter: "{0}"`.
    InvalidDelimiter,
    /// `expected {0} delimiters, found {1}`.
    ExpectedDelimiterCount,
    /// `line cannot end before it starts`.
    LineEndsBeforeStart,
    /// `cannot draw a horizontal line at offset {0} in a matrix with {1} rows`.
    CannotDrawHorizontalLine,
    /// `cannot draw a vertical line at offset {0} in a matrix with {1} columns`.
    CannotDrawVerticalLine,
    /// `expected a single-codepoint symbol`.
    ExpectedSingleCodepointSymbol,
    /// `array must contain at least one marker`.
    MarkerArrayEmpty,
    /// Crystalline-only: a term item given as an array of another length.
    /// `array must contain exactly two entries`.
    ArrayTwoEntries,
    /// `expected term item or array`.
    ExpectedTermItemOrArray,
    /// `constructing a document is only supported in the bundle target`.
    DocumentBundleOnly,
    /// `try enabling the bundle target`.
    TryEnablingBundleTarget,
    /// ``or use a `set document(..)` rule to configure metadata``.
    TrySetDocumentRule,
    /// `path must not contain a backslash`.
    PathContainsBackslash,
    /// `` use forward slashes instead: `"{0}"` ``.
    UseForwardSlashes,
    /// ``path `{0}` would escape the bundle root``.
    PathEscapesBundleRoot,
    /// `path must have at least one component`.
    PathNoComponents,
    /// `URL must not be empty`.
    UrlMustNotBeEmpty,
    /// `unknown style: {0}`.
    UnknownStyle,
    /// Crystalline-only: loading a theme file is I/O, which L1 does not do.
    /// `theme files are not supported; expected none or auto, found {0}`.
    ThemeFilesUnsupported,
    /// `document title was not set`.
    DocumentTitleNotSet,
    /// `` set the title with `set document(title: [...])` ``.
    TrySetDocumentTitle,
    /// `` or provide an explicit body with `title[..]` ``.
    TryTitleBody,
    /// `cannot be constructed manually`.
    CannotBeConstructedManually,
    /// `expected outline entry`.
    ExpectedOutlineEntry,
    /// `{0} must have a location`.
    ElementMustHaveLocation,
    /// `try using a show rule to customize the outline.entry instead`.
    TryShowRuleOutlineEntry,
    /// `must be called within the context of an outline`.
    MustBeInOutline,
    /// `text is not locatable`.
    TextNotLocatable,
    /// Crystalline-only: the outline target is limited to one kind of heading, figure or table.
    /// `outline(target:): only headings, figures and tables of one kind are supported, found {0}`.
    OutlineTargetUnsupported,
    /// ``cannot use `grid.hline` as a table line``.
    GridHlineAsTableLine,
    /// ``cannot use `grid.vline` as a table line``.
    GridVlineAsTableLine,
    /// ``cannot use `grid.header` as a table header``.
    GridHeaderAsTableHeader,
    /// ``cannot use `grid.footer` as a table footer``.
    GridFooterAsTableFooter,
    /// Crystalline-only: the language allows it, the table model merges headers of distinct levels only.
    /// `cannot have more than one table header of the same level`.
    TableHeaderLevelDuplicate,
    /// `cannot have more than one footer`.
    MoreThanOneFooter,
    /// `footer must end at the last row`.
    FooterMustEndAtLastRow,
    /// Crystalline-only: per-side cell insets are not modelled by this entry point.
    /// `expected a uniform length, found {0}`.
    UniformLengthExpected,
    /// `cannot place a grid header within another header or footer`.
    GridHeaderInGroup,
    /// `cannot place a table header within another header or footer`.
    TableHeaderInGroup,
    /// `cannot place a grid footer within another footer or header`.
    GridFooterInGroup,
    /// `cannot place a table footer within another footer or header`.
    TableFooterInGroup,
    /// Crystalline-only: the heading level is limited to 1 through 6.
    /// `heading level must be at most 6`.
    HeadingLevelTooLarge,
    /// `assertion failed`.
    AssertionFailed,
    /// `assertion failed: {0}`.
    AssertionFailedMessage,
    /// `equality assertion failed: value {0} was not equal to {1}`.
    EqualityAssertionFailed,
    /// `equality assertion failed: {0}`.
    EqualityAssertionFailedMessage,
    /// `inequality assertion failed: value {0} was equal to {1}`.
    InequalityAssertionFailed,
    /// `inequality assertion failed: {0}`.
    InequalityAssertionFailedMessage,
    /// `panicked`.
    Panicked,
    /// `panicked with: {0}`.
    PanickedWith,
    /// `label name must not be empty`.
    LabelNameEmpty,
    /// ``use `label({0})` to create a label``.
    TryLabelFunction,
    /// ``the numeral system `hebrew` cannot represent zero``.
    HebrewCannotRepresentZero,
    /// ``the number {0} is too large to be represented with the `arabic.o` numeral system``.
    NumeralTooLargeCircled,
    /// `this will become a hard error in the future`.
    WillBecomeHardError,
    /// Crystalline-only: the language accepts a pattern without a counting symbol.
    /// `numbering pattern must contain a counting symbol such as '1', 'a', or 'i'`.
    NumberingPatternNoSymbol,
    /// Crystalline-only: the world has no plugin host.
    /// `plugins are not supported by this world`.
    PluginsUnsupported,
    /// `expected plugin function`.
    ExpectedPluginFunction,
    /// `array must contain exactly two items`.
    ArrayTwoItems,
    /// `the first item determines the value for the X axis and the second item the value for the Y axis`.
    ArrayAxesHint,
    /// `a length needs a unit - did you mean {0}pt?`.
    TryLengthUnit,
    /// Crystalline-only: ADR-0054 leaves a gradient body of a tiling out of scope.
    /// `a gradient is not supported as the body of a tiling`.
    TilingGradientUnsupported,
    /// Crystalline-only: the language does not reject a non-finite angle.
    /// `angle must be finite`.
    AngleMustBeFinite,
    /// `tile size must be non-zero and non-infinite`.
    TileSizeNonZero,
    /// `tile size must be absolute`.
    TileSizeAbsolute,
    /// `tile spacing must be absolute`.
    TileSpacingAbsolute,
    /// `tile offset must not be font-relative`.
    TileOffsetNotFontRelative,
    /// Crystalline-only: a named argument the language has but this implementation leaves out of scope.
    /// ``the argument `{0}` is not supported``.
    NamedArgumentUnsupported,
    /// Crystalline-only: the global `replace` has no vanilla counterpart.
    /// `pattern must not be empty`.
    ReplacePatternEmpty,
    /// `invalid mime type`.
    InvalidMimeType,
    /// `symbol {0} is not callable`.
    SymbolNotCallable,
    /// ``expected `top` or `bottom`, found {0}``.
    ExpectedTopBottomFound,
    /// `unknown image format`.
    UnknownImageFormat,
    /// `failed to decode image (format does not match file extension)`.
    ImageFormatMismatch,
    /// Crystalline-only: the language embeds a PDF page as an image.
    /// `PDF images are not supported yet`.
    PdfImagesUnsupported,
    /// Crystalline-only: the language accepts a tiling as text fill.
    /// `a tiling is not supported as a text fill`.
    TilingTextFillUnsupported,
    /// `text direction must be horizontal`.
    TextDirectionHorizontal,
    /// `gradients and tilings on text must be relative to the parent`.
    TextPaintRelativeParent,
    /// ``make sure to set `relative: auto` on your text fill``.
    TrySetRelativeAuto,
    /// Crystalline-only: the language clamps the weight instead of rejecting it.
    /// `font weight must be between 100 and 900`.
    FontWeightOutOfRange,
    /// `font fallback list must not be empty`.
    FontFallbackEmpty,
    /// Crystalline-only: the language names this field `name`, not `family`.
    /// `font dictionary must contain a family`.
    FontDictFamilyMissing,
    /// `array item may not contain a comma`.
    ArrayItemContainsComma,
    /// `array item may not contain a space`.
    ArrayItemContainsSpace,
    /// `the array attribute will be encoded as a comma-separated string`.
    ArrayAttrCommaSeparated,
    /// `the array attribute will be encoded as a space-separated string`.
    ArrayAttrSpaceSeparated,
    /// `CSS lengths that are not expressible as Typst lengths are not yet supported`.
    CssLengthsUnsupported,
    /// `you can use `html.elem` to create a raw attribute`.
    UseHtmlElemRawAttribute,
    /// ``src` must not be empty`.
    SrcMustNotBeEmpty,
    /// ``src` must not start or end with a comma`.
    SrcNoEdgeComma,
    /// `cannot specify both `width` and `density``.
    WidthAndDensityExclusive,
    /// `tag name must not be empty`.
    TagNameEmpty,
    /// `attribute name must not be empty`.
    AttributeNameEmpty,
    /// `the character {0} is not valid in a tag name`.
    CharInvalidInTagName,
    /// `the character {0} is not valid in an attribute name`.
    CharInvalidInAttributeName,
    /// `unexpected key {0}`.
    UnexpectedKey,
    /// `unexpected key {0}, valid keys are {1}`.
    UnexpectedKeyValid,
    /// Crystalline-only: the language accepts a negative value, the layout does not model it.
    /// `negative values are not supported for `{0}``.
    NegativeUnsupported,
    /// Crystalline-only: the language accepts a zero thickness.
    /// `stroke thickness must be greater than zero`.
    StrokeThicknessNotPositive,
    /// `expected `top`, `horizon`, or `bottom`, found {0}`.
    ExpectedTopHorizonBottomFound,
    /// Crystalline-only: `layout` is intercepted at the call site and has no function body.
    /// ``layout` cannot be called through a function value`.
    LayoutCalledIndirectly,
    /// Crystalline-only: `measure` is intercepted at the call site and has no function body.
    /// ``measure` cannot be called through a function value`.
    MeasureCalledIndirectly,
    /// `parent-scoped positioning is currently only available for floating placement`.
    PlaceParentNeedsFloat,
    /// `you can enable floating placement with `place(float: true, ..)``.
    TryPlaceFloat,
    /// Crystalline-only: the language does not validate the miter limit.
    /// `miter limit must be finite and greater than zero`.
    MiterLimitInvalid,
    /// ``inside` and `outside` are mutually exclusive with `left` and `right``.
    InsideOutsideExclusive,
    /// `cannot use `table.hline` as a grid line`.
    TableHlineAsGridLine,
    /// `cannot use `table.vline` as a grid line`.
    TableVlineAsGridLine,
    /// `cannot use `table.header` as a grid header`.
    TableHeaderAsGridHeader,
    /// `cannot use `table.footer` as a grid footer`.
    TableFooterAsGridFooter,
    /// Crystalline-only: the grid model cannot order several headers around explicit lines.
    /// `ordered headers with explicit lines are not supported`.
    OrderedHeadersWithLines,
    /// Crystalline-only: the language resolves a relative vertex against the container at layout, the constructor runs at evaluation.
    /// `a relative coordinate cannot be resolved at evaluation time`.
    RelativeCoordinateUnsupported,
    /// Crystalline-only: the tuple form of a curve segment is a crystalline interface.
    /// `unknown curve segment kind `{0}``.
    CurveUnknownSegmentKind,
    /// Crystalline-only: the language accepts a curve without segments.
    /// `curve needs at least one segment`.
    CurveNeedsSegment,
    /// `cannot create curve with infinite size`.
    CurveInfiniteSize,
    /// Crystalline-only: the tuple form of a curve segment is a crystalline interface.
    /// `curve segment {0} (`{1}`) needs {2} points`.
    CurveSegmentPoints,
    /// Crystalline-only: the tuple form of a curve segment is a crystalline interface.
    /// `curve segment {0} (`{1}`) has an invalid `{2}` point`.
    CurveSegmentPoint,
    /// Crystalline-only: the language accepts a polygon without vertices.
    /// `polygon needs at least one vertex`.
    PolygonNeedsVertex,
    /// `cannot create polygon with infinite size`.
    PolygonInfiniteSize,
    /// Crystalline-only: `dx` and `dy` are placement arguments the language does not give to `line`.
    /// ``dx` and `dy` cannot be combined with `end`, `length` or `angle``.
    LineDxDyConflict,
    /// Hint: ``use `insert` to add or update values``.
    UseInsertToAddValues,
    /// `` unknown variable `{0}` ``.
    UnknownVariable,
    /// Hint: `` if you meant to use subtraction, try adding spaces around the minus sign: `{0}` ``.
    TrySpacesAroundMinus,
    /// Hint: `` if you meant to use subtraction, try adding spaces around the minus signs: `{0}` ``.
    TrySpacesAroundMinuses,
    /// `variables from outside the function are read-only and cannot be modified`.
    CapturedReadOnlyFunction,
    /// `variables from outside the context expression are read-only and cannot be modified`.
    CapturedReadOnlyContext,
    /// `cannot mutate a constant: {0}`.
    CannotMutateConstant,
    /// `cannot mutate a temporary value`.
    CannotMutateTemporary,
    /// `cannot mutate fields on {0}`.
    CannotMutateFields,
    /// `fields on {0} are not yet mutable`.
    FieldsNotYetMutable,
    /// Hint: `try creating a new {0} with the updated field value instead`.
    TryCreatingNewWithField,
    /// `{0} does not have accessible fields`.
    NoAccessibleFields,
    /// `cannot destructure {0}`.
    CannotDestructure,
    /// `cannot destructure named pattern from an array`.
    CannotDestructureNamedFromArray,
    /// `cannot destructure unnamed pattern from dictionary`.
    CannotDestructureUnnamedFromDict,
    /// `cannot assign to this expression`.
    CannotAssignToExpression,
    /// `too many elements to destructure`.
    TooManyElementsToDestructure,
    /// `not enough elements to destructure`.
    NotEnoughElementsToDestructure,
    /// Hint: `the provided array has a length of {0}, but the pattern expects an empty array`.
    DestructureExpectsEmpty,
    /// Hint: `the provided array has a length of {0}, but the pattern expects a single element`.
    DestructureExpectsOne,
    /// Hint: `the provided array has a length of {0}, but the pattern expects {1} elements`.
    DestructureExpectsCount,
    /// Hint: `the provided array has a length of {0}, but the pattern expects at least 1 element`.
    DestructureExpectsAtLeastOne,
    /// Hint: `the provided array has a length of {0}, but the pattern expects at least {1} elements`.
    DestructureExpectsAtLeast,
    /// `cannot directly call dictionary keys as functions`.
    CannotCallDictKeys,
    /// `cannot directly call named argument fields as functions`.
    CannotCallNamedFields,
    /// `` `{0}` is not a valid method for type `{1}` ``.
    NotValidMethodForType,
    /// `` `{0}` is not a valid method for element `{1}` ``.
    NotValidMethodForElement,
    /// `` element {0} has no method `{1}` ``.
    ElementHasNoMethod,
    /// Hint: `` to call the stored function, wrap the field access in parentheses: `({0})(..)` ``.
    TryCallStoredFunction,
    /// Hint: `` to call the stored function, use code mode and wrap the field access in parentheses: `#({0})(..)` ``.
    TryCallStoredFunctionMath,
    /// Hint: `try adding a space before the parentheses`.
    TryAddSpaceBeforeParens,
    /// Hint: `` to access the `{0}` field, remove the function arguments: `{1}` ``.
    TryAccessFieldRemovingArguments,
    /// Hint: `` to access the `{0}` key, remove the function arguments: `{1}` ``.
    TryAccessKeyRemovingArguments,
    /// Hint: `` to access the `{0}` argument, remove the function arguments: `{1}` ``.
    TryAccessArgumentRemovingArguments,
    /// Hint: `dictionary keys cannot be used with method syntax as keys could conflict with built-in method names`.
    DictKeysNoMethodSyntax,
    /// Hint: `named arguments cannot be used with method syntax as argument names could conflict with built-in method names`.
    NamedArgsNoMethodSyntax,
    /// Crystalline-only: the language exposes a constructor for every element, this implementation has none for internal variants.
    /// `calling this element function is not supported`.
    CallingElementUnsupported,
    /// ``cannot access field `{0}` because the `{1}` feature is not enabled``.
    FieldFeatureNotEnabled,
    /// Hint: ``try enabling the `{0}` feature``.
    TryEnablingFeature,
    /// Hint: `see https://typst.app/help/compiler-features for more details`.
    SeeCompilerFeatures,
    /// `field "{0}" in {1} is not known at this point`.
    FieldNotKnownYet,
    /// `field "{0}" in {1} is not known at this point and no default was specified`.
    FieldNotKnownYetNoDefault,
    /// `{0} does not have field "{1}"`.
    ElementNoField,
    /// `{0} does not have field "{1}" and no default was specified`.
    ElementNoFieldNoDefault,
    /// `{0} does not contain field "{1}"`.
    DoesNotContainField,
    /// `type {0} does not contain field "{1}"`.
    TypeDoesNotContainField,
    /// `` type {0} does not contain field `{1}` ``.
    TypeDoesNotContainFieldTicks,
    /// `cannot access fields on type {0}`.
    CannotAccessFieldsOnType,
    /// `cannot access fields on user-defined functions`.
    CannotAccessFieldsOnUserFunctions,
    /// `` function `{0}` does not contain field `{1}` ``.
    FunctionNoField,
    /// `` module `{0}` does not contain `{1}` ``.
    ModuleNoItem,
    /// `unknown symbol modifier`.
    UnknownSymbolModifier,
    /// `cannot spread {0}`.
    CannotSpread,
    /// Crystalline-only: the language accepts a spread in `counter.display`, the call is evaluated syntactically here.
    /// `spread not allowed in counter.display()`.
    CounterDisplaySpreadUnsupported,
    /// `` `where()` can only be called on element functions ``.
    WhereOnlyOnElementFunctions,
    /// `` element `{0}` does not have field `{1}` ``.
    ElementWhereNoField,
    /// `{0} is not locatable`.
    NotLocatable,
    /// ``label `<{0}>` does not exist in the document``.
    LabelDoesNotExist,
    /// `cannot convert this alignment to a side`.
    CannotConvertAlignmentToSide,
    /// ``cannot convert a length with non-zero em units (`{0}`) to {1}``.
    LengthEmConversion,
    /// Hint: ``use `length.to-absolute()` to resolve its em component (requires context)``.
    TryLengthToAbsolute,
    /// Hint: ``or use `length.abs.{0}()` instead to ignore its em component``.
    TryLengthAbsUnit,
    /// `named-argument syntax can only be used with functions`.
    NamedArgSyntaxFunctionsOnly,
    /// `spread-argument syntax can only be used with functions`.
    SpreadArgSyntaxFunctionsOnly,
    /// Hint: `` `{0}` is not a function ``.
    NotAFunction,
    /// Hint: `` to render the colon as text, escape it: `{0}` ``.
    TryEscapeColon,
    /// Hint: `` to render the dots as text, add a space: `{0}` ``.
    TryAddSpaceAfterDots,
    /// ``expected `start`, `left`, `center`, `right`, or `end`, found {0}``.
    ExpectedHorizontalAlignment,
    /// Hint: `` if you meant to use a literal, try adding a hash before it: `#{0}` ``.
    TryHashLiteral,
    /// Hint: `` `{0}` is not available directly in math, but is in the standard library ``.
    NotAvailableInMath,
    /// Hint: `` to access `{0}` in code mode you can add a hash: `#{0}` ``.
    TryHashCodeMode,
    /// Hint: `` or access `{0}` in math mode by using the `std` module: `std.{0}` ``.
    TryStdModule,
    /// Hint: `` if you meant to display multiple letters as is, try adding spaces between each letter: `{0}` ``.
    TrySpacedLetters,
    /// Hint: `` or if you meant to display this as text, try placing it in quotes: `"{0}"` ``.
    TryQuotedText,
    /// `cyclic import`.
    CyclicImport,
    /// `cannot import from user-defined functions`.
    CannotImportFromUserFunctions,
    /// `unnecessary import rename to same name`.
    UnnecessaryImportRename,
    /// `this import has no effect`.
    ImportHasNoEffect,
    /// `dynamic import requires an explicit name`.
    DynamicImportNeedsName,
    /// `` you can name the import with `as` ``.
    TryNameImportAs,
    /// `module name would not be a valid identifier`.
    InvalidModuleName,
    /// `` you can rename the import with `as` ``.
    TryRenameImportAs,
    /// ``cannot import `{0}` because the `{1}` feature is not enabled``.
    ImportFeatureNotEnabled,
    /// `unresolved import`.
    UnresolvedImport,
    /// Crystalline-only: the language includes the module's content, which this implementation does not keep.
    /// `cannot include a module value`.
    CannotIncludeModule,
    /// `include the module's file path instead`.
    TryIncludeModuleFile,
    /// `cannot break outside of loop`.
    CannotBreakOutsideLoop,
    /// `cannot continue outside of loop`.
    CannotContinueOutsideLoop,
    /// `cannot return outside of function`.
    CannotReturnOutsideFunction,
    /// Crystalline-only: an internal invariant of closure parameters.
    /// `invalid parameter pattern`.
    InvalidParameterPattern,
    /// `cannot subtract {0} from {1}`.
    CannotSubtract,
    /// `cannot multiply {0} with {1}`.
    CannotMultiply,
    /// `cannot divide {0} by {1}`.
    CannotDivide,
    /// `cannot apply '{0}' to {1} and {2}`.
    CannotApplyBinary,
    /// `cannot apply unary '+' to {0}`.
    CannotApplyUnaryPlus,
    /// `cannot apply unary '-' to {0}`.
    CannotApplyUnaryMinus,
    /// `cannot apply '{0}' to {1}`.
    CannotApplyUnary,
    /// `cannot compare {0} and {1}`.
    CannotCompare,
    /// `cannot compare {0} with {1}`.
    CannotCompareValues,
    /// `cannot join {0} with {1}`.
    CannotJoin,
    /// `cannot divide by zero`.
    CannotDivideByZero,
    /// `cannot repeat this array {0} times`.
    CannotRepeatArray,
    /// `cannot repeat this string {0} times`.
    CannotRepeatString,
    /// Crystalline-only: the language panics on an out-of-range duration or datetime.
    /// `the result is out of range`.
    ResultOutOfRange,
    /// `cannot divide these two relative lengths`.
    CannotDivideRelativeLengths,
    /// `cannot divide these two lengths`.
    CannotDivideLengths,
    /// `cannot add two horizontal alignments`.
    CannotAddTwoHorizontalAlignments,
    /// `cannot add two vertical alignments`.
    CannotAddTwoVerticalAlignments,
    /// `cannot add two 2D alignments`.
    CannotAddTwoBothAlignments,
    /// `cannot add a horizontal and a 2D alignment`.
    CannotAddHorizontalAndBoth,
    /// `cannot add a vertical and a 2D alignment`.
    CannotAddVerticalAndBoth,
    /// ``cannot access variable `{0}` because the `{1}` feature is not enabled``.
    VariableFeatureNotEnabled,
    /// `cannot spread {0} into array`.
    CannotSpreadIntoArray,
    /// `cannot spread {0} into dictionary`.
    CannotSpreadIntoDictionary,
    /// `` add a colon to create a dictionary instead: `{0}` ``.
    TryAddColonForDictionary,
    /// `this return unconditionally discards the content before it`.
    ReturnDiscardsContent,
    /// ``try omitting the `return` to automatically join all values``.
    TryOmitReturn,
    /// `state/counter updates are content that must end up in the document to have an effect`.
    StateCounterUpdatesNeedDocument,
    /// `cannot loop over {0}`.
    CannotLoopOver,
    /// `loop seems to be infinite`.
    LoopSeemsInfinite,
    /// Crystalline-only: the language does not warn about an empty file.
    /// `source file is empty`.
    EmptySourceFile,
    /// ``label `<{0}>` is not attached to anything``.
    LabelNotAttached,
    /// `value of {0} did not converge`.
    ValueDidNotConverge,
    /// `value of the page counter did not converge`.
    PageCounterDidNotConverge,
    /// `the following values were observed:{0}`.
    ObservedValues,
    /// `see https://typst.app/help/state-convergence for help`.
    SeeStateConvergence,
    /// Crystalline-only: the language only reports the depth limit.
    /// `show rule cycle detected`.
    ShowRuleCycle,
    /// Crystalline-only: the language only reports the depth limit.
    /// `the loop repeated a content form between steps {0} and {1} (rules involved: {2})`.
    ShowRuleLoopRepeated,
    /// `maximum show rule depth exceeded`.
    MaxShowRuleDepth,
    /// `maybe a show rule matches its own output`.
    MaybeShowRuleMatchesOwnOutput,
    /// `maybe there are too deeply nested elements`.
    MaybeTooDeeplyNested,
    /// Crystalline-only: an opt-in diagnostic mode of this implementation.
    /// `full error: cyclic recursion - a content form repeated along the revisit path (the show rule rewrites into something that reappears)`.
    ShowRuleRecursionCyclic,
    /// Crystalline-only: an opt-in diagnostic mode of this implementation.
    /// `full error: non-convergent recursion - passed the limit without repeating or stabilizing (check that the rule terminates, or that it is legitimate deep recursion)`.
    ShowRuleRecursionNonConvergent,
    /// Crystalline-only: the show rule model of this implementation is narrower than the language's.
    /// `selector kind '{0}' is not supported in a show rule`.
    UnsupportedShowSelectorKind,
    /// Crystalline-only: the show rule model of this implementation is narrower than the language's.
    /// `` `where` selector on a non-node base is not supported in a show rule ``.
    UnsupportedShowWhereBase,
    /// Crystalline-only: the show rule model of this implementation is narrower than the language's.
    /// `selector is not supported in a show rule`.
    UnsupportedShowSelector,
    /// Crystalline-only: the named-fields font dictionary is a form of this implementation.
    /// `font dictionary fields must be named with identifiers`.
    FontDictFieldsNamed,
    /// Crystalline-only: the legacy font dictionary form of this implementation.
    /// `spread is not supported in a font dictionary`.
    FontDictSpreadUnsupported,
    /// `unknown bibliography format (must be .yaml/.yml or .bib)`.
    UnknownBibliographyFormat,
    /// `failed to load CSL style ({0})`.
    FailedToLoadCslStyle,
    /// `bibliography contains entry with empty key`.
    BibliographyEmptyKey,
    /// `page numbers start at one`.
    PageNumbersStartAtOne,
    /// `page range must not be empty`.
    PageRangeEmpty,
    /// `start of page range cannot be larger than end`.
    PageRangeStartAfterEnd,
    /// `PDF cannot conform to {0} and {1} at the same time`.
    PdfConflictingVersions,
    /// `choose at most one PDF/A standard`.
    PdfMultipleArchival,
    /// `choose at most one PDF/UA standard`.
    PdfMultipleAccessibility,
    /// `{0} are mutually incompatible because they do not have any overlapping PDF versions`.
    PdfNoOverlappingRange,
    /// `{0} is not compatible with {1}`.
    PdfVersionOutOfRange,
    /// `{0} requires version {1}`.
    PdfRequiresVersion,
    /// `{0} requires a version between {1} and {2}`.
    PdfRequiresVersionBetween,
    /// Crystalline-only: the language displays any value a show rule returns.
    /// `show rule must return content or string, found {0}`.
    ShowRuleMustReturnContent,
    /// Crystalline-only: the language accepts a string here.
    /// `show rule on an element selector needs a function or content, found string`.
    ShowRuleTypeSelectorNeedsFunction,
    /// Crystalline-only: the language accepts a string here.
    /// `show rule on a label selector needs a function or content, found string`.
    ShowRuleLabelSelectorNeedsFunction,
    /// `unknown property: {0}`.
    UnknownProperty,
    /// Crystalline-only: the language reports an error here and this implementation warns.
    /// `#set math.{0}(...) is not recognized as a configurable element`.
    SetMathElementUnrecognized,
    /// Crystalline-only: the language reports an error here and this implementation warns.
    /// `in the language this is an error; matching its message is still pending`.
    SetMathElementUnrecognizedHint,
    /// Crystalline-only: this implementation accepts the parameter without applying it.
    /// `#set math.{0}({1}:) is part of the language but has no effect yet`.
    SetMathParameterNoEffect,
    /// Crystalline-only: this implementation accepts the parameter without applying it.
    /// `the parameter is accepted and ignored; the document compiles without it`.
    SetMathParameterNoEffectHint,
    /// `` `show page` is not supported and has no effect ``.
    ShowPageUnsupported,
    /// ``customize pages with `set page(..)` instead``.
    TryCustomizePagesSet,
    /// `` `show par: set block(spacing: ..)` has no effect anymore ``.
    ShowParSetBlockNoEffect,
    /// ``write `set par(spacing: ..)` instead``.
    TryParSpacing,
    /// `this is specific to paragraphs as they are not considered blocks anymore`.
    ParagraphsNotBlocks,
    /// Crystalline-only: the show rule model of this implementation has no selector-less form here.
    /// `show rule needs a selector`.
    ShowRuleNeedsSelector,
    /// `only element functions can be used in set rules`.
    OnlyElementFunctionsInSetRules,
    /// Crystalline-only: an implementation limit.
    /// `set: target '{0}' is not supported yet`.
    SetTargetUnsupported,
    /// Crystalline-only: an implementation limit.
    /// `supported targets: heading, page, figure, text, par, table, smartquote`.
    SetTargetsSupportedHint,
    /// Crystalline-only: an implementation limit.
    /// `{0}: property '{1}' is not supported yet`.
    SetPropertyUnsupported,
    /// Crystalline-only: an implementation limit.
    /// `see ADR-{1} for properties covered by set {0}`.
    SetPropertySeeAdr,
    /// Crystalline-only: an implementation limit.
    /// `properties of set {0} are not captured yet`.
    SetPropertiesNotCaptured,
    /// Crystalline-only: an implementation limit.
    /// `par: global selection has partial support`.
    ParGlobalSelectionPartial,
    /// Crystalline-only: an implementation limit.
    /// `global selection is certified for Latin words of uniform style and policy at constant width; other cases keep incremental selection`.
    ParGlobalSelectionHint,
    /// Crystalline-only: an implementation limit.
    /// `set: {0} has no effect yet`.
    SetPropertyNoEffect,
    /// Crystalline-only: an implementation limit.
    /// `the declaration was accepted and will be ignored`.
    SetDeclarationIgnored,
    /// Crystalline-only: an implementation limit.
    /// `text.fallback affects SVG images; ordinary text fallback remains unsupported`.
    TextFallbackSvgOnly,
    /// Crystalline-only: an implementation limit.
    /// `text.costs: widow/orphan protection is limited to paragraphs prepared with uniform vertical metrics`.
    TextCostsPartial,
    /// Crystalline-only: an implementation limit.
    /// `columns, notes and mixed content do not have certified regional protection yet`.
    TextCostsPartialHint,
    /// `unknown font family: {0}`.
    UnknownFontFamily,
    /// `expected two or three letter language code (ISO 639-1/2/3)`.
    ExpectedLanguageCode,
    /// `maximum layout depth exceeded`.
    MaxLayoutDepth,
    /// `try to reduce the amount of nesting in your layout`.
    TryReduceLayoutNesting,
    /// `maximum HTML depth exceeded`.
    MaxHtmlDepth,
    /// `try to reduce the amount of nesting of your HTML`.
    TryReduceHtmlNesting,
    /// `maximum function call depth exceeded`.
    MaxCallDepth,
    /// `unexpected keys {0}, valid keys are {1}`.
    UnexpectedKeysValid,
    /// `expected 2 characters, found {0} characters`.
    ExpectedTwoCharacters,
    /// `expected 2 characters, found 1 character`.
    ExpectedTwoCharactersFoundOne,
    /// `expected 2 quotes, found {0} quotes`.
    ExpectedTwoQuotes,
    /// `expected 2 quotes, found 1 quote`.
    ExpectedTwoQuotesFoundOne,
    /// `invalid Unicode codepoint: {0}`.
    InvalidUnicodeCodepoint,
    /// Crystalline-only: an element name the registry does not hold; no valid document reaches it.
    /// `` unknown dynamic element: `{0}` ``.
    DynamicElementUnknown,
    /// Crystalline-only: the language panics when a source is too large to number.
    /// `cannot number source spans`.
    SourceSpansNotNumberable,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// ``bibliography entry `{0}` missing after conversion``.
    BibliographyEntryMissing,
    /// `failed to decode image ({0})`.
    FailedToDecodeImage,
    /// ``label `<{0}>` occurs multiple times in the document``.
    LabelOccursMultiple,
    /// `cannot reference without page numbering`.
    CannotReferenceWithoutPageNumbering,
    /// `` you can enable page numbering with `#set page(numbering: "1")` ``.
    TryEnablePageNumbering,
    /// `cannot reference raw directly, try putting it into a figure`.
    CannotReferenceRaw,
    /// `cannot reference equation without numbering`.
    CannotReferenceEquationWithoutNumbering,
    /// `` you can enable equation numbering with `#set math.equation(numbering: "1.")` ``.
    TryEnableEquationNumbering,
    /// `cannot reference text`.
    CannotReferenceText,
    /// `cannot reference heading without numbering`.
    CannotReferenceHeadingWithoutNumbering,
    /// `` you can enable heading numbering with `#set heading(numbering: "1.")` ``.
    TryEnableHeadingNumbering,
    /// `cannot reference figure without numbering`.
    CannotReferenceFigureWithoutNumbering,
    /// `repeat with no size restrictions`.
    RepeatUnbounded,
    /// `tile size must be non-zero`.
    TileSizeZero,
    /// `try setting the size manually`.
    TrySettingTileSize,
    /// Crystalline-only: the language does not report a non-finite spacing.
    /// `tile spacing must be finite`.
    TileSpacingFinite,
    /// Crystalline-only: the language does not report a non-finite offset.
    /// `tile offset must be finite`.
    TileOffsetFinite,
    /// Crystalline-only: the language does not report a non-finite angle.
    /// `tile angle must be finite`.
    TileAngleFinite,
    /// Crystalline-only: the language derives the size of such a body.
    /// `tile size must be explicit for a color or gradient body`.
    TileSizeExplicit,
    /// Crystalline-only: the language does not report a degenerate pitch.
    /// `tile pitch must be positive and finite`.
    TilePitchPositive,
    /// `x and y cannot both be auto`.
    TransformBothAuto,
    /// `please specify the figure's supplement`.
    FigureSupplementRequired,
    /// `` vertical floating placement must be `auto`, `top`, or `bottom` ``.
    FigureFloatPlacementVertical,
    /// `page configuration is not allowed inside of containers`.
    PageConfigInContainer,
    /// Crystalline-only: the format options are a crystalline extension.
    /// `format set rules are not allowed inside of containers`.
    FormatRuleInContainer,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `expected {0}, found {1} in internal option {2}`.
    InternalOptionExpected,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `unrecognized PDF standard name in internal option {0}`.
    InternalPdfStandardUnrecognized,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `conflicting PDF standards in internal option {0}`.
    InternalPdfStandardsConflict,
    /// `tag may contain only printable ASCII characters`.
    TagPrintableAscii,
    /// `` found invalid cluster `"{0}"` ``.
    TagInvalidCluster,
    /// `tag must be one to four characters in length`.
    TagLength,
    /// `found {0} characters`.
    TagCharacterCount,
    /// `spaces may only appear as padding following a tag`.
    TagSpacePadding,
    /// ``occurred in tag at index {0} (`"{1}"`)``.
    TagOccurredAt,
    /// `cell would conflict with header also spanning row {0}`.
    CellConflictsWithHeader,
    /// `try moving the cell or the header`.
    TryMovingCellOrHeader,
    /// `cell position too large`.
    CellPositionTooLarge,
    /// `cell could not be placed at invalid column {0}`.
    CellInvalidColumn,
    /// `cell's colspan would cause it to exceed the available column(s)`.
    CellColspanExceeds,
    /// `try placing the cell in another position or reducing its colspan`.
    TryPlacingCellElsewhere,
    /// `cell could not be placed in row {0} because it was full`.
    CellRowFull,
    /// `try specifying your cells in a different order`.
    TrySpecifyingCellOrder,
    /// `attempted to place a second cell at column {0}, row {1}`.
    SecondCellAtPosition,
    /// `cell would span a previously placed cell at column {0}, row {1}`.
    CellSpansPlacedCell,
    /// `try specifying your cells in a different order or reducing the cell's rowspan or colspan`.
    TrySpecifyingOrderOrSpan,
    /// Crystalline-only: the ordered header form is a crystalline interface.
    /// `header rows would conflict with an earlier cell`.
    HeaderRowsConflictEarlierCell,
    /// Crystalline-only: the ordered header form is a crystalline interface.
    /// `header row groups must be ordered and nonoverlapping`.
    HeaderGroupsOverlap,
    /// Crystalline-only: the ordered header form is a crystalline interface.
    /// `table header cannot follow footer`.
    HeaderAfterFooter,
    /// Crystalline-only: the ordered header form is a crystalline interface.
    /// `header level must be positive`.
    HeaderLevelNotPositive,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `grid must have at least one column`.
    GridNeedsColumn,
    /// `cannot place horizontal line at invalid row {0}`.
    HLineInvalidRow,
    /// `cannot place horizontal line at the 'bottom' position of the bottom border (y = {0})`.
    HLineBottomBorder,
    /// `set the line's position to 'top' or place it at a smaller 'y' index`.
    TryHLinePosition,
    /// `cannot place vertical line at invalid column {0}`.
    VLineInvalidColumn,
    /// `cannot place vertical line at the 'end' position of the end border (x = {0})`.
    VLineEndBorder,
    /// `set the line's position to 'start' or place it at a smaller 'x' index`.
    TryVLinePosition,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `figure counter snapshot could not be verified`.
    FigureCounterSnapshotUnverified,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `page counter snapshot could not be verified`.
    PageCounterSnapshotUnverified,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `page running source plan could not be verified`.
    PageRunningPlanUnverified,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `bundle body target metadata does not match body count`.
    BundleTargetCountMismatch,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid original column source index`.
    ColumnSourceIndexInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `grid source projection does not match selected cells`.
    GridProjectionMismatch,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `placed cell source index is outside its projection`.
    GridCellSourceIndexOutside,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid source-owned grid projection`.
    GridProjectionInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid grid source order`.
    GridSourceOrderInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `math callbacks require the callback-aware layout entrypoint`.
    MathCallbacksNeedEntrypoint,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid or incomplete document numbering input`.
    PageRunningNumberingInputInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid page running contribution ownership`.
    PageRunningContributionInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid or duplicate page running resolution`.
    PageRunningResolutionInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `table header replay requires its completed source occurrence`.
    TableHeaderReplayNeedsOccurrence,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid generated wrapper source edge`.
    GeneratedWrapperEdgeInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `missing planned source child`.
    PlannedSourceChildMissing,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `missing physical page template binding`.
    PageTemplateBindingMissing,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid mixed source-part route count`.
    SourcePartRouteCountInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid source-part route`.
    SourcePartRouteInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `ordered table items require logical preparation`.
    OrderedTableItemsNeedPreparation,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `missing singleton column source child`.
    SingletonColumnChildMissing,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid prepared table header ranges`.
    TableHeaderRangesInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `table header replay has no original allocation scope`.
    TableHeaderReplayNoScope,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `table header replay changed its source allocation footprint`.
    TableHeaderReplayFootprintChanged,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `table header group unexpectedly fragmented`.
    TableHeaderGroupFragmented,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `internal page operator marker is not callable`.
    PageOperatorMarkerNotCallable,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `internal page context environment token is not callable`.
    PageContextTokenNotCallable,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `internal prepared page context token is not callable`.
    PreparedPageContextTokenNotCallable,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `page running requires a retained occurrence frame`.
    PageRunningFrameRequired,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `page running source has no allocation owner`.
    PageRunningNoAllocationOwner,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `page running allocation frame belongs to another arena`.
    PageRunningFrameOtherArena,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid page running reusable request ownership`.
    PageRunningRequestOwnershipInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid page running template ownership`.
    PageRunningTemplateOwnershipInvalid,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `internal reference token is not callable`.
    ReferenceTokenNotCallable,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `internal reference passthrough token is not callable`.
    ReferencePassthroughTokenNotCallable,
    /// Crystalline-only: an internal invariant that no valid document reaches.
    /// `invalid internal reference producer`.
    ReferenceProducerInvalid,
    /// `unexpected end of block comment`.
    UnexpectedEndOfBlockComment,
    /// ``consider escaping the `*` with a backslash or opening the block comment with `/*```.
    EscapeStarOrOpenComment,
    /// `unclosed Unicode escape sequence`.
    UnclosedUnicodeEscape,
    /// `unclosed raw text`.
    UnclosedRawText,
    /// ``automatic links cannot contain unbalanced brackets, use the `link` function instead``.
    LinkUnbalancedBrackets,
    /// `label cannot be empty`.
    LabelEmpty,
    /// `unclosed label`.
    UnclosedLabel,
    /// `unclosed string`.
    UnclosedString,
    /// ``the character `{0}` is not valid in code``.
    CharNotValidInCode,
    /// ```{0}` is not valid in code``.
    StrNotValidInCode,
    /// `the preceding hash is causing this to parse in code mode`.
    PrecedingHashCodeMode,
    /// ``try escaping the preceding hash: `\#```.
    TryEscapingHash,
    /// `you are already in code mode`.
    AlreadyInCodeMode,
    /// ``try removing the `#```.
    TryRemovingHash,
    /// ``in Typst, `and` is used for logical AND``.
    AndForLogicalAnd,
    /// ``in Typst, `or` is used for logical OR``.
    OrForLogicalOr,
    /// ``in Typst, `not` is used for negation``.
    NotForNegation,
    /// ``or did you mean to write `!=` for not-equal?``.
    MeantNotEqual,
    /// ``in Typst, `!=` is used for not-equal``.
    NotEqualOperator,
    /// ``invalid number suffix: `{0}```.
    InvalidNumberSuffix,
    /// ``invalid floating point number: `{0}```.
    InvalidFloatingPointNumber,
    /// `{0} numbers cannot have a suffix`.
    NumberCannotHaveSuffix,
    /// ``invalid {0} number: `{1}```.
    InvalidBaseNumber,
    /// ``try using a decimal number: `{0}```.
    TryUsingDecimalNumber,
    /// `expected {0}`.
    ExpectedThing,
    /// `unexpected {0}`.
    UnexpectedToken,
    /// ``keyword `{0}` is not allowed as an identifier; try `{0}_` instead``.
    KeywordNotIdentifier,
    /// `unclosed delimiter`.
    UnclosedDelimiter,
    /// `maximum parsing depth exceeded`.
    MaxParsingDepth,
    /// `duplicate key: {0}`.
    DuplicateKey,
    /// `duplicate parameter: {0}`.
    DuplicateParameter,
    /// `duplicate binding: {0}`.
    DuplicateBinding,
    /// `only one argument sink is allowed`.
    OnlyOneArgumentSink,
    /// `only one destructuring sink is allowed`.
    OnlyOneDestructuringSink,
    /// `try using a backslash escape: \]`.
    BackslashEscapeRightBracket,
    /// `labels can only be applied in markup mode`.
    LabelsOnlyInMarkup,
    /// ``try wrapping your code in a markup block (`[ ]`)``.
    WrapInMarkupBlock,
    /// `there may not be any spaces before the argument list`.
    NoSpacesBeforeArguments,
    /// `destructuring patterns must be wrapped in parentheses`.
    DestructuringNeedsParens,
    /// `no text within stars`.
    NoTextWithinStars,
    /// `no text within underscores`.
    NoTextWithinUnderscores,
    /// `using multiple consecutive stars (e.g. **) has no additional effect`.
    MultipleStarsNoEffect,
    /// `using multiple consecutive underscores (e.g. __) has no additional effect`.
    MultipleUnderscoresNoEffect,
    /// `assets are only supported in the bundle target`.
    AssetsOnlyInBundleTarget,
    /// ``html export is only available when `--features html` is passed``.
    HtmlExportRequiresFeatureFlag,
    /// Hint: `html export is under active development and incomplete`.
    HtmlExportUnderDevelopment,
    /// Hint: `see {0} for more information`.
    SeeIssueForMoreInformation,
    /// ``html export is only available when the `html` feature is enabled``.
    HtmlExportRequiresFeatureEnabled,
    /// Hint: `` to enable both bundle and html export, pass `--features bundle,html` ``.
    EnableBundleAndHtmlFeatures,
    /// ``bundle export is only available when `--features bundle` is passed``.
    BundleExportRequiresFeatureFlag,
    /// Hint: `bundle export is experimental`.
    BundleExportExperimental,
    /// `{0} is not allowed at the top-level in bundle export`.
    NotAllowedAtBundleTopLevel,
    /// Hint: ``try wrapping the content in a `document` instead``.
    TryWrappingInDocument,
    /// ``path `{0}` occurs multiple times in the bundle``.
    PathOccursMultipleTimesInBundle,
    /// `page set rule was ignored during HTML export`.
    PageSetRuleIgnoredInHtml,
    /// `heading of level {0} was transformed to <div role="heading" aria-level="{1}">, which is not supported by all assistive technology`.
    HeadingTransformedToDiv,
    /// Hint: `HTML only supports <h1> to <h6>, not <h{0}>`.
    HtmlOnlySupportsH1ToH6,
    /// Hint: `you may want to restructure your document so that it doesn't contain deep headings`.
    RestructureDeepHeadings,
    /// `unknown document format`.
    UnknownDocumentFormat,
    /// Hint: ``try specifying the `format` explicitly``.
    TrySpecifyingFormat,
    /// `cannot enable tagged PDF and export a page range`.
    CannotEnableTaggedPdfWithPageRange,
    /// `exporting a page range disables PDF tagging`.
    PageRangeDisablesPdfTagging,
    /// Hint: `the resulting PDF will be inaccessible`.
    ResultingPdfInaccessible,
    /// Hint: ``set `pdf(tagged: false)` to silence this warning``.
    SetPdfTaggedFalseToSilence,
    /// ``cannot set `pdf(tagged: false)` when exporting a {0} document``.
    CannotDisableTaggingForStandard,
    /// Hint: `` using `pdf(pages: ...)` implies `pdf(tagged: false)` ``.
    PagesImplyTaggedFalse,
    /// `PDF/UA-1 error: missing document title`.
    PdfUa1MissingDocumentTitle,
    /// `PDF/UA-1 error: missing alt text`.
    PdfUa1MissingAltText,
    /// Hint: `make sure your images and equations have alt text`.
    AddAltTextHint,
    /// `attempted to attach file {0} twice`.
    AttachedFileTwice,
    /// `` `{0}` element must be the only element in the document ``.
    HtmlElementMustBeOnly,
    /// `HTML void elements must not have children`.
    HtmlVoidElementsNoChildren,
    /// `HTML raw text element cannot have non-text children`.
    HtmlRawTextNonTextChildren,
    /// `document did not converge within five attempts`.
    DocumentDidNotConverge,
    /// Hint: `see {0} additional warning for more details`.
    SeeAdditionalWarning,
    /// Hint: `see {0} additional warnings for more details`.
    SeeAdditionalWarnings,
    /// Hint: `see https://typst.app/help/convergence for help`.
    SeeConvergenceHelp,
    /// `--make-deps is deprecated, use --deps and --deps-format instead`.
    MakeDepsDeprecated,
    /// `` using `--pages` implies `--pdf-tagged=false` ``.
    PagesImplyUntagged,
    /// Hint: ``add `--pdf-tagged=false` to silence this warning``.
    AddPdfTaggedFalseToSilence,
    /// `cannot export multiple images to stdout`.
    CannotExportMultipleImagesToStdout,
    /// `cannot export multiple images without a page number template ({0}) in the output path`.
    CannotExportMultipleImagesWithoutTemplate,
    /// Crystalline-only: `contextual stability could not be verified`.
    ContextualStabilityUnverified,
    /// Crystalline-only: `html.frame body contains content unsupported by paged layout`.
    HtmlFrameUnsupportedContent,
    /// Crystalline-only: `html.frame must be resolved by the HTML compilation pipeline`.
    HtmlFrameMustBeResolved,
    /// Crystalline-only: `HTML export does not yet support this content`.
    HtmlExportUnsupportedContent,
    /// Crystalline-only: `HTML contextual expansion left unresolved content`.
    HtmlContextualExpansionUnresolved,
    /// Crystalline-only: `legacy certificate replay used external World resources`.
    LegacyCertificateUsedExternalWorld,
    /// Crystalline-only: `source plan preparation unexpectedly produced diagnostics`.
    SourcePlanUnexpectedDiagnostics,
    /// Crystalline-only: `layout did not converge before callback realization`.
    LayoutDidNotConvergeBeforeCallbacks,
    /// Crystalline-only: `layout callbacks did not converge`.
    LayoutCallbacksDidNotConverge,
    /// Crystalline-only: `query result has no locatable element`.
    QueryResultNotLocatable,
    /// Crystalline-only: `invalid selector: empty`.
    InvalidSelectorEmpty,
    /// Crystalline-only: `invalid selector: empty label`.
    InvalidSelectorEmptyLabel,
    /// Crystalline-only: `` invalid selector: complex selectors (e.g. `kind.where(...)`) not supported in P206C; got `{0}` ``.
    InvalidSelectorComplex,
    /// Crystalline-only: ``invalid selector: unknown kind name `{0}`; expected one of: heading, figure, citation, metadata, state, state_update, outline, bibliography, equation, counter_update, table, list, enum, par, link, raw, quote, footnote``.
    InvalidSelectorUnknownKind,
    /// Crystalline-only: `failed to prepare SVG PDF ({0})`.
    FailedToPrepareSvgPdf,
    /// Crystalline-only: `unknown image format; the image was omitted`.
    UnknownImageFormatOmitted,
    /// Crystalline-only: ``variable font `{0}` requires instancing, but Python/fontTools is not available``.
    VariableFontRequiresInstancing,
    /// Crystalline-only: `failed to instantiate variable font for {0}/{1}; using the default instance`.
    VariableFontInstancingFailed,
    /// Crystalline-only: `footnote body [{0}] exceeds available column/page height and may be truncated or overlap content`.
    FootnoteBodyExceedsHeight,
    /// Crystalline-only: `SVG foreignObject content may be unsupported`.
    SvgForeignObjectUnsupported,
    /// Crystalline-only: `realized page numbers exceed page store`.
    BundleRealizedPagesExceedStore,
    /// Crystalline-only: `realized page numbers do not match final document (rendered {0}, store {1})`.
    BundleRealizedPagesMismatch,
    /// Crystalline-only: `realized page numbers do not match final document (offset {0}, rendered {1}, store {2})`.
    BundleRealizedPagesMismatchAtOffset,
    /// Crystalline-only: `missing realized logical page number`.
    MissingRealizedLogicalPageNumber,
    /// Crystalline-only: `missing realized page numbering span`.
    MissingRealizedPageNumberingSpan,
    /// Crystalline-only: `missing realized page supplement`.
    MissingRealizedPageSupplement,
    /// Crystalline-only: `missing realized bundle page store`.
    MissingRealizedBundlePageStore,
    /// Crystalline-only: `page offset overflow`.
    BundlePageOffsetOverflow,
    /// Crystalline-only: `bundle page offset exceeds realized page store`.
    BundlePageOffsetExceedsStore,
    /// Crystalline-only: `bundle page store does not match rendered documents`.
    BundlePageStoreMismatch,
    /// Crystalline-only: `{0} document must have exactly one page`.
    ImageDocumentNeedsOnePage,
    /// `file not found (searched at {0})`.
    FileNotFound,
    /// `failed to load file (access denied)`.
    FileAccessDenied,
    /// `failed to load file (is a directory)`.
    FileIsDirectory,
    /// `not a Typst source file`.
    FileNotSource,
    /// `file is not valid UTF-8`.
    FileInvalidUtf8,
    /// `failed to load file`.
    FailedToLoadFile,
    /// `failed to load file ({0})`.
    FailedToLoadFileWith,
    /// `cannot access file system from here`.
    CannotAccessFileSystem,
    /// ``path `{0}` would escape the {1} root``.
    PathEscapesRoot,
    /// `path must not contain a backslash`.
    PathBackslash,
    /// Crystalline-only: c
    /// `path would escape its sandbox root`.
    PathEscapesSandbox,
    /// Crystalline-only: c
    /// `current file is outside its sandbox root`.
    CurrentFileOutsideSandbox,
    /// Crystalline-only: c
    /// `current file has an invalid virtual path`.
    CurrentFileInvalidVirtualPath,
    /// Crystalline-only: c
    /// `invalid root virtual path`.
    InvalidRootVirtualPath,
    /// Crystalline-only: c
    /// `package root not found for {0}`.
    PackageRootNotFound,
    /// Crystalline-only: c
    /// `this world cannot read files by path`.
    WorldReadUnsupported,
    /// Crystalline-only: c
    /// `this world cannot include sources by path`.
    WorldIncludeUnsupported,
    /// Crystalline-only: c
    /// `this world cannot resolve packages`.
    WorldPackagesUnsupported,
    /// `package not found (searched for {0})`.
    PackageNotFound,
    /// `package found, but version {0} does not exist (latest is {1})`.
    PackageVersionNotFound,
    /// `failed to download package ({0})`.
    FailedToDownloadPackage,
    /// Crystalline-only: c
    /// `failed to download package (I/O at {0}: {1})`.
    FailedToDownloadPackageIo,
    /// Crystalline-only: c
    /// `failed to download package index`.
    FailedToDownloadPackageIndex,
    /// Crystalline-only: c
    /// `failed to read package index`.
    FailedToReadPackageIndex,
    /// Crystalline-only: c
    /// `package index is invalid`.
    PackageIndexInvalid,
    /// Crystalline-only: c
    /// `failed to read custom CA certificate`.
    CustomCaUnreadable,
    /// Crystalline-only: c
    /// `custom CA certificate is empty`.
    CustomCaEmpty,
    /// Crystalline-only: c
    /// `custom CA certificate contains invalid PEM`.
    CustomCaInvalidPem,
    /// Crystalline-only: c
    /// `custom CA certificate contains no certificates`.
    CustomCaNoCertificates,
    /// Crystalline-only: c
    /// `custom CA certificate is invalid`.
    CustomCaInvalid,
    /// `package manifest is malformed ({0})`.
    PackageManifestMalformed,
    /// Crystalline-only: c
    /// `` missing field `{0}` ``.
    MissingField,
    /// `failed to load WebAssembly module ({0})`.
    FailedToLoadWasmModule,
    /// `plugin does not export its memory`.
    PluginMissingMemory,
    /// Crystalline-only: c
    /// ``plugin function `{0}` not found``.
    PluginFunctionNotFound,
    /// Crystalline-only: c
    /// ``plugin function `{0}` has a parameter that is not a 32-bit integer``.
    PluginParamNotI32,
    /// Crystalline-only: c
    /// ``plugin function `{0}` does not return exactly one 32-bit integer``.
    PluginResultNotOneI32,
    /// `plugin function takes {0} argument, but {1} was given`.
    PluginTakesOneArgumentOneGiven,
    /// `plugin function takes {0} argument, but {1} were given`.
    PluginTakesOneArgumentManyGiven,
    /// `plugin function takes {0} arguments, but {1} was given`.
    PluginTakesManyArgumentsOneGiven,
    /// `plugin function takes {0} arguments, but {1} were given`.
    PluginTakesManyArgumentsManyGiven,
    /// `plugin panicked: {0}`.
    PluginPanicked,
    /// `plugin tried to {0} out of bounds: pointer {1} is out of bounds for {2} of length {3}`.
    PluginOutOfBounds,
    /// `plugin errored with: {0}`.
    PluginErroredWith,
    /// `plugin errored, but did not return a valid error message`.
    PluginErroredNoMessage,
    /// `plugin did not respect the protocol`.
    PluginProtocolViolated,
    /// Crystalline-only: c
    /// `plugin module not found`.
    PluginModuleNotFound,
    /// Crystalline-only: c
    /// `destination already exists: {0}`.
    DestinationAlreadyExists,
    /// Crystalline-only: c
    /// `template package has no readable typst.toml`.
    TemplateManifestUnreadable,
    /// Crystalline-only: c
    /// `template package has an invalid typst.toml`.
    TemplateManifestInvalid,
    /// Crystalline-only: c
    /// `package does not contain a [template] section`.
    TemplateSectionMissing,
    /// Crystalline-only: c
    /// `template package directory is not accessible`.
    TemplatePackageInaccessible,
    /// Crystalline-only: c
    /// `template path does not exist`.
    TemplatePathMissing,
    /// Crystalline-only: c
    /// `template path escapes the package root`.
    TemplatePathEscapes,
    /// Crystalline-only: c
    /// `template entrypoint does not exist`.
    TemplateEntrypointMissing,
    /// Crystalline-only: c
    /// `template entrypoint escapes the template directory`.
    TemplateEntrypointEscapes,
    /// Crystalline-only: c
    /// `destination parent does not exist: {0}`.
    DestinationParentMissing,
    /// Crystalline-only: c
    /// `destination must have a directory name`.
    DestinationNeedsName,
    /// Crystalline-only: c
    /// `failed to create staging directory: {0}`.
    FailedToCreateStaging,
    /// Crystalline-only: c
    /// `failed to finalize project: {0}`.
    FailedToFinalizeProject,
    /// Crystalline-only: c
    /// `package cache directory is unavailable`.
    PackageCacheUnavailable,
    /// Crystalline-only: c
    /// `package data directory is unavailable`.
    PackageDataUnavailable,
    /// Crystalline-only: c
    /// `typst.toml has no [package] section`.
    ManifestNoPackageSection,
    /// Crystalline-only: c
    /// `template manifest identity does not match the requested package`.
    TemplateIdentityMismatch,
    /// Crystalline-only: c
    /// `[template].{0} is missing`.
    TemplateFieldMissing,
    /// Crystalline-only: c
    /// `[template].{0} must be a relative path inside the package`.
    TemplateFieldNotRelative,
    /// Crystalline-only: c
    /// `failed to read template: {0}`.
    FailedToReadTemplate,
    /// Crystalline-only: c
    /// `failed to inspect template: {0}`.
    FailedToInspectTemplate,
    /// Crystalline-only: c
    /// `template contains a symbolic link; refusing unsafe materialization`.
    TemplateHasSymlink,
    /// Crystalline-only: c
    /// `failed to create template directory: {0}`.
    FailedToCreateTemplateDirectory,
    /// Crystalline-only: c
    /// `failed to copy template file: {0}`.
    FailedToCopyTemplateFile,
    /// Crystalline-only: c
    /// `main file not found: {0}`.
    MainFileNotFound,
    /// `root directory not found (searched at {0})`.
    RootDirectoryNotFound,
    /// `source file must be contained in project root`.
    SourceOutsideRoot,
    /// Crystalline-only: c
    /// `I/O error: {0}`.
    IoError,
    /// `input file not found (searched at {0})`.
    InputFileNotFound,
    /// Crystalline-only: c
    /// `input path must have a file name: {0}`.
    InputPathNeedsFileName,
    /// `cannot write bundle to standard output`.
    CannotWriteBundleToStdout,
    /// `cannot enable PDF tags when exporting a page range`.
    CannotEnablePdfTagsWithPageRange,
    /// `cannot disable PDF tags when exporting a {0} document`.
    CannotDisablePdfTagsForStandard,
    /// `using --pages implies --pdf-tagged=false`.
    PagesImplyPdfTaggedFalse,
    /// `failed to read source from stdin: {0}`.
    FailedToReadStdin,
    /// `a file without an extension is not usually a Typst file`.
    FileWithoutExtensionHint,
    /// Crystalline-only: c
    /// `failed to acquire compilation metadata: {0}`.
    FailedToAcquireMetadata,
    /// Crystalline-only: c
    /// `failed to acquire diagnostic metadata: {0}`.
    FailedToAcquireDiagnosticMetadata,
    /// Crystalline-only: c
    /// `failed to write {0}: {1}`.
    FailedToWriteOutput,
    /// Crystalline-only: c
    /// `failed to write timings {0}: {1}`.
    FailedToWriteTimings,
    /// Crystalline-only: c
    /// `failed to write dependencies {0}: {1}`.
    FailedToWriteDependencies,
    /// `its behaviour may change at any time`.
    HtmlBehaviourMayChange,
    /// `do not rely on this feature for production use cases`.
    DoNotRelyOnProduction,
    /// Crystalline-only: c
    /// ``eval with `--in` supports only the paged target``.
    EvalInSupportsOnlyPaged,
    /// Crystalline-only: c
    /// `failed to determine current directory: {0}`.
    FailedToDetermineCwd,
    /// Crystalline-only: c
    /// `failed to acquire current directory: {0}`.
    FailedToAcquireCwd,
    /// Crystalline-only: c
    /// `failed to acquire expression source: {0}`.
    FailedToAcquireExpressionSource,
    /// Crystalline-only: c
    /// `failed to write eval output: {0}`.
    FailedToWriteEvalOutput,
    /// Crystalline-only: c
    /// `failed to write query output: {0}`.
    FailedToWriteQueryOutput,
    /// Crystalline-only: c
    /// `failed to write font list: {0}`.
    FailedToWriteFontList,
    /// Crystalline-only: c
    /// `failed to write info: {0}`.
    FailedToWriteInfo,
    /// Crystalline-only: c
    /// `failed to serialize info: {0}`.
    FailedToSerializeInfo,
    /// Crystalline-only: c
    /// `failed to write completions: {0}`.
    FailedToWriteCompletions,
    /// Crystalline-only: c
    /// `` unknown runtime feature: `{0}` ``.
    UnknownRuntimeFeature,
    /// ``the `typst query` subcommand is deprecated``.
    QueryDeprecated,
    /// ``use `{0}` instead``.
    UseCommandInstead,
    /// Crystalline-only: c
    /// `failed to evaluate selector: {0}`.
    FailedToEvaluateSelector,
    /// Crystalline-only: c
    /// `text is not locatable`.
    QueryTextNotLocatable,
    /// Crystalline-only: c
    /// `query result is not an array`.
    QueryResultNotArray,
    /// Crystalline-only: c
    /// `cannot print {0} in raw format`.
    CannotPrintInRawFormat,
    /// Crystalline-only: c
    /// `` `--format=raw` only supports strings and bytes ``.
    RawFormatOnlyStringsAndBytes,
    /// `expected exactly one element, found {0}`.
    ExpectedExactlyOneElement,
    /// `no such field found for element`.
    NoSuchFieldForElement,
    /// Crystalline-only: c
    /// `failed to serialize result: {0}`.
    FailedToSerializeResult,
    /// Crystalline-only: c
    /// `watch requires a file output; stdout is not supported`.
    WatchRequiresFileOutput,
    /// Crystalline-only: c
    /// `failed to start local server: {0}`.
    FailedToStartLocalServer,
    /// Crystalline-only: c
    /// `failed to finalize watch dependencies: {0}`.
    FailedToFinalizeWatchDependencies,
    /// Crystalline-only: c
    /// `failed to replace {0} atomically: {1}`.
    FailedToReplaceAtomically,
    /// Crystalline-only: c
    /// `failed to discard watch staging: {0}`.
    FailedToDiscardWatchStaging,
    /// `page range must have start or end`.
    PageRangeNeedsBound,
    /// `page range must end at a page after the start`.
    PageRangeEndBeforeStart,
    /// `page range must have a single hyphen`.
    PageRangeSingleHyphen,
    /// `not a valid page number`.
    InvalidPageNumber,
    /// Crystalline-only: c
    /// `invalid document ID: expected a UUID (e.g., f81d4fae-7dec-11d0-a765-00a0c91e6bf6)`.
    InvalidDocumentId,
    /// Crystalline-only: c
    /// `invalid input '{0}': expected the form key=value`.
    InvalidInputEntry,
    /// Crystalline-only: c
    /// `{0} lock is poisoned`.
    FileLockPoisoned,
    /// Crystalline-only: c
    /// `source spans cannot be numbered`.
    SourceSpansNotNumbered,
    /// Crystalline-only: c
    /// `FileId counter exhausted`.
    FileIdCounterExhausted,
    /// Crystalline-only: c
    /// `graph acquisition failed`.
    GraphAcquisitionFailed,
    /// Crystalline-only: c
    /// `SVG preparation is unavailable in this image provider`.
    SvgPreparationUnavailable,
    /// Crystalline-only: c
    /// `SVG resource diagnostics unavailable`.
    SvgResourceDiagnosticsUnavailable,
    /// Crystalline-only: c
    /// `prepared SVG exceeds size limit`.
    SvgPreparedTooLarge,
    /// Crystalline-only: c
    /// `SVG exceeds size limit`.
    SvgTooLarge,
    /// Crystalline-only: c
    /// `invalid SVGZ: {0}`.
    SvgInvalidSvgz,
    /// Crystalline-only: c
    /// `decompressed SVG exceeds size limit`.
    SvgDecompressedTooLarge,
    /// Crystalline-only: c
    /// `SVG resource recursion limit exceeded`.
    SvgRecursionLimit,
    /// Crystalline-only: c
    /// `SVG aggregate resource size limit exceeded`.
    SvgAggregateLimit,
    /// Crystalline-only: c
    /// `invalid SVG UTF-8: {0}`.
    SvgInvalidUtf8,
    /// Crystalline-only: c
    /// `invalid SVG XML: {0}`.
    SvgInvalidXml,
    /// Crystalline-only: c
    /// `document root is not an SVG element`.
    SvgRootNotSvg,
    /// Crystalline-only: c
    /// `external SVG URL is not supported`.
    SvgExternalUrlUnsupported,
    /// Crystalline-only: c
    /// `SVG resource has no parent`.
    SvgResourceNoParent,
    /// Crystalline-only: c
    /// `invalid SVG resource path: {0}`.
    SvgInvalidResourcePath,
    /// Crystalline-only: c
    /// `cyclic SVG resource`.
    SvgCyclicResource,
    /// Crystalline-only: c
    /// `invalid SVG: {0}`.
    SvgInvalid,
    /// Crystalline-only: c
    /// `SVG resource size limit exceeded`.
    SvgResourceTooLarge,
    /// Crystalline-only: c
    /// `unsupported SVG image resource`.
    SvgUnsupportedImageResource,
    /// Crystalline-only: c
    /// `{0}; {1}`.
    ErrorsJoined,
    /// `package specification must start with '@'`.
    PackageSpecMissingAt,
    /// `package specification is missing namespace`.
    PackageSpecMissingNamespace,
    /// ``{0}` is not a valid package namespace`.
    PackageSpecInvalidNamespace,
    /// `package specification is missing name`.
    PackageSpecMissingName,
    /// ``{0}` is not a valid package name`.
    PackageSpecInvalidName,
    /// `package specification is missing version`.
    PackageSpecMissingVersion,
    /// `version number is missing {0} version`.
    PackageVersionMissingComponent,
    /// ``{0}` is not a valid {1} version`.
    PackageVersionInvalidComponent,
    /// `version number has unexpected fourth component: `{0}``.
    PackageVersionUnexpectedComponent,
    /// `component index out of bounds (index: {0}, len: {1})`.
    VersionComponentOutOfBounds,
    /// `cannot outline {0}`.
    CannotOutline,
    /// ``{0}` is deprecated, use `{1}` instead`.
    SymbolDeprecated,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `unexpected content outside a BibTeX entry at position {0}`.
    BibtexUnexpectedContent,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `expected an entry type after '@'`.
    BibtexExpectedEntryType,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `unsupported BibTeX entry type: '@{0}'`.
    BibtexUnsupportedEntryType,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `expected a comma or a closing brace after a field in '{0}'`.
    BibtexExpectedFieldSeparator,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `expected an entry key`.
    BibtexExpectedKey,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `expected a field name`.
    BibtexExpectedFieldName,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `field value ended unexpectedly`.
    BibtexValueEndedEarly,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `invalid field value at position {0}`.
    BibtexInvalidValue,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `unclosed brace in field value`.
    BibtexUnclosedBrace,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `unclosed quote in field value`.
    BibtexUnclosedQuote,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `entry '{0}' is missing: {1}`.
    BibtexMissingField,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `entry '{0}': invalid year`.
    BibtexInvalidYear,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `expected '{0}' but the file ended`.
    BibtexExpectedCharEnd,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `expected '{0}' but found '{1}' at position {2}`.
    BibtexExpectedCharFound,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `WebP image buffer is too large`.
    ImageWebpBufferTooLarge,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `invalid WebP RGBA buffer`.
    ImageInvalidWebpRgbaBuffer,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `invalid WebP RGB buffer`.
    ImageInvalidWebpRgbBuffer,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `SVG PDF object ID limit exceeded`.
    SvgPdfObjectIdLimit,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `SVG PDF form has no root object`.
    SvgPdfNoRootObject,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `SVG PDF form contains an unresolved resource`.
    SvgPdfUnresolvedResource,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `SVG PDF xref missing`.
    SvgPdfXrefMissing,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `SVG PDF xref offset missing`.
    SvgPdfXrefOffsetMissing,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `SVG PDF xref out of range`.
    SvgPdfXrefOutOfRange,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `unsupported SVG backend xref representation`.
    SvgBackendXrefUnsupported,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `invalid SVG backend xref subsection`.
    SvgBackendXrefSubsectionInvalid,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `truncated SVG backend xref`.
    SvgBackendXrefTruncated,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `invalid SVG backend xref entry`.
    SvgBackendXrefEntryInvalid,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `invalid SVG backend object boundary`.
    SvgBackendObjectBoundaryInvalid,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `invalid SVG backend object header`.
    SvgBackendObjectHeaderInvalid,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `invalid SVG backend object end`.
    SvgBackendObjectEndInvalid,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `SVG PDF resource count mismatch`.
    SvgPdfResourceCountMismatch,
    /// `found {0} instead of {1} fields in line {2}`.
    CsvUnequalLengths,
    /// `{0} at {1}:{2}`.
    DetailAtPosition,
    /// `{0} in {1}`.
    DetailInFile,
    /// `{0} in {1}:{2}:{3}`.
    DetailInFileAt,
    /// Crystalline-only: this repository's own text, with no vanilla counterpart.
    /// `{0}`.
    JoinedMessages,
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
        Self { key: MessageKey::External, args: vec![MessageArg::External(text.into())] }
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
        Self { severity: Severity::Error, span, message, hints: vec![], trace: vec![] }
    }

    /// A warning with `message` (ADR-0133).
    pub fn warning(span: Span, message: Message) -> Self {
        Self { severity: Severity::Warning, span, message, hints: vec![], trace: vec![] }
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
        self.to_string() == *other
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
            .with_hint(Message::new(MessageKey::TryRemovingName, vec![MessageArg::Name("x".into())]));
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
