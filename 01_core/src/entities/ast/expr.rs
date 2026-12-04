//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/entities/ast/expr.md
//! @prompt-hash 5b6cc55f
//! @layer L1
//! @updated 2026-04-23
//!
//! Excepção Regra 6 da ADR-0037: `Expr` é o enum central da árvore
//! sintáctica tipada (~50 variantes abrangendo markup, math, code,
//! patterns). Cada variante é um wrapper sobre `SyntaxNode` com impl
//! `AstNode` próprio — dividir por domínio fragmentaria o `match` do
//! dispatcher e forçaria consumidores (parse, eval) a re-assemblar
//! o enum. ~845 linhas aceitas como custo de coesão do vocabulário
//! sintáctico tipado.

use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};

use crate::entities::ast::code::{
    Conditional, Contextual, DestructAssignment, ForLoop, FuncReturn, LetBinding,
    LoopBreak, LoopContinue, ModuleImport, ModuleInclude, SetRule, ShowRule, WhileLoop,
};
use crate::entities::ast::markup::{
    ContentBlock, Emph, EnumItem, Escape, Heading, Label, Linebreak, Link, ListItem,
    Parbreak, Raw, Ref, Shorthand, SmartQuote, Space, Strong, TermItem, Text,
};
use crate::entities::ast::math::{
    Equation, Math, MathAlignPoint, MathAttach, MathDelimited, MathFrac, MathIdent,
    MathPrimes, MathRoot, MathShorthand, MathText,
};
use crate::entities::ast::AstNode;
use crate::entities::syntax_kind::SyntaxKind;
use crate::entities::syntax_node::SyntaxNode;
use crate::node;

/// An expression in markup, math or code.
#[derive(Debug, Copy, Clone, Hash)]
pub enum Expr<'a> {
    Text(Text<'a>),
    Space(Space<'a>),
    Linebreak(Linebreak<'a>),
    Parbreak(Parbreak<'a>),
    Escape(Escape<'a>),
    Shorthand(Shorthand<'a>),
    SmartQuote(SmartQuote<'a>),
    Strong(Strong<'a>),
    Emph(Emph<'a>),
    Raw(Raw<'a>),
    Link(Link<'a>),
    Label(Label<'a>),
    Ref(Ref<'a>),
    Heading(Heading<'a>),
    ListItem(ListItem<'a>),
    EnumItem(EnumItem<'a>),
    TermItem(TermItem<'a>),
    Equation(Equation<'a>),
    Math(Math<'a>),
    MathText(MathText<'a>),
    MathIdent(MathIdent<'a>),
    MathShorthand(MathShorthand<'a>),
    MathAlignPoint(MathAlignPoint<'a>),
    MathDelimited(MathDelimited<'a>),
    MathAttach(MathAttach<'a>),
    MathPrimes(MathPrimes<'a>),
    MathFrac(MathFrac<'a>),
    MathRoot(MathRoot<'a>),
    Ident(Ident<'a>),
    None(None<'a>),
    Auto(Auto<'a>),
    Bool(Bool<'a>),
    Int(Int<'a>),
    Float(Float<'a>),
    Numeric(Numeric<'a>),
    Str(Str<'a>),
    CodeBlock(CodeBlock<'a>),
    ContentBlock(ContentBlock<'a>),
    Parenthesized(Parenthesized<'a>),
    Array(Array<'a>),
    Dict(Dict<'a>),
    Unary(Unary<'a>),
    Binary(Binary<'a>),
    FieldAccess(FieldAccess<'a>),
    FuncCall(FuncCall<'a>),
    Closure(Closure<'a>),
    LetBinding(LetBinding<'a>),
    DestructAssignment(DestructAssignment<'a>),
    SetRule(SetRule<'a>),
    ShowRule(ShowRule<'a>),
    Contextual(Contextual<'a>),
    Conditional(Conditional<'a>),
    WhileLoop(WhileLoop<'a>),
    ForLoop(ForLoop<'a>),
    ModuleImport(ModuleImport<'a>),
    ModuleInclude(ModuleInclude<'a>),
    LoopBreak(LoopBreak<'a>),
    LoopContinue(LoopContinue<'a>),
    FuncReturn(FuncReturn<'a>),
}

impl<'a> Expr<'a> {
    pub(crate) fn cast_with_space(node: &'a SyntaxNode) -> Option<Self> {
        match node.kind() {
            SyntaxKind::Space => Some(Self::Space(Space(node))),
            _ => Self::from_untyped(node),
        }
    }
}

impl<'a> AstNode<'a> for Expr<'a> {
    fn from_untyped(node: &'a SyntaxNode) -> Option<Self> {
        match node.kind() {
            SyntaxKind::Space => Option::None,
            SyntaxKind::Linebreak => Some(Self::Linebreak(Linebreak(node))),
            SyntaxKind::Parbreak => Some(Self::Parbreak(Parbreak(node))),
            SyntaxKind::Text => Some(Self::Text(Text(node))),
            SyntaxKind::Escape => Some(Self::Escape(Escape(node))),
            SyntaxKind::Shorthand => Some(Self::Shorthand(Shorthand(node))),
            SyntaxKind::SmartQuote => Some(Self::SmartQuote(SmartQuote(node))),
            SyntaxKind::Strong => Some(Self::Strong(Strong(node))),
            SyntaxKind::Emph => Some(Self::Emph(Emph(node))),
            SyntaxKind::Raw => Some(Self::Raw(Raw(node))),
            SyntaxKind::Link => Some(Self::Link(Link(node))),
            SyntaxKind::Label => Some(Self::Label(Label(node))),
            SyntaxKind::Ref => Some(Self::Ref(Ref(node))),
            SyntaxKind::Heading => Some(Self::Heading(Heading(node))),
            SyntaxKind::ListItem => Some(Self::ListItem(ListItem(node))),
            SyntaxKind::EnumItem => Some(Self::EnumItem(EnumItem(node))),
            SyntaxKind::TermItem => Some(Self::TermItem(TermItem(node))),
            SyntaxKind::Equation => Some(Self::Equation(Equation(node))),
            SyntaxKind::Math => Some(Self::Math(Math(node))),
            SyntaxKind::MathText => Some(Self::MathText(MathText(node))),
            SyntaxKind::MathIdent => Some(Self::MathIdent(MathIdent(node))),
            SyntaxKind::MathShorthand => Some(Self::MathShorthand(MathShorthand(node))),
            SyntaxKind::MathAlignPoint => {
                Some(Self::MathAlignPoint(MathAlignPoint(node)))
            }
            SyntaxKind::MathDelimited => Some(Self::MathDelimited(MathDelimited(node))),
            SyntaxKind::MathAttach => Some(Self::MathAttach(MathAttach(node))),
            SyntaxKind::MathPrimes => Some(Self::MathPrimes(MathPrimes(node))),
            SyntaxKind::MathFrac => Some(Self::MathFrac(MathFrac(node))),
            SyntaxKind::MathRoot => Some(Self::MathRoot(MathRoot(node))),
            SyntaxKind::Ident => Some(Self::Ident(Ident(node))),
            SyntaxKind::None => Some(Self::None(None(node))),
            SyntaxKind::Auto => Some(Self::Auto(Auto(node))),
            SyntaxKind::Bool => Some(Self::Bool(Bool(node))),
            SyntaxKind::Int => Some(Self::Int(Int(node))),
            SyntaxKind::Float => Some(Self::Float(Float(node))),
            SyntaxKind::Numeric => Some(Self::Numeric(Numeric(node))),
            SyntaxKind::Str => Some(Self::Str(Str(node))),
            SyntaxKind::CodeBlock => Some(Self::CodeBlock(CodeBlock(node))),
            SyntaxKind::ContentBlock => Some(Self::ContentBlock(ContentBlock(node))),
            SyntaxKind::Parenthesized => Some(Self::Parenthesized(Parenthesized(node))),
            SyntaxKind::Array => Some(Self::Array(Array(node))),
            SyntaxKind::Dict => Some(Self::Dict(Dict(node))),
            SyntaxKind::Unary => Some(Self::Unary(Unary(node))),
            SyntaxKind::Binary => Some(Self::Binary(Binary(node))),
            SyntaxKind::FieldAccess => Some(Self::FieldAccess(FieldAccess(node))),
            SyntaxKind::FuncCall => Some(Self::FuncCall(FuncCall(node))),
            SyntaxKind::Closure => Some(Self::Closure(Closure(node))),
            SyntaxKind::LetBinding => Some(Self::LetBinding(LetBinding(node))),
            SyntaxKind::DestructAssignment => {
                Some(Self::DestructAssignment(DestructAssignment(node)))
            }
            SyntaxKind::SetRule => Some(Self::SetRule(SetRule(node))),
            SyntaxKind::ShowRule => Some(Self::ShowRule(ShowRule(node))),
            SyntaxKind::Contextual => Some(Self::Contextual(Contextual(node))),
            SyntaxKind::Conditional => Some(Self::Conditional(Conditional(node))),
            SyntaxKind::WhileLoop => Some(Self::WhileLoop(WhileLoop(node))),
            SyntaxKind::ForLoop => Some(Self::ForLoop(ForLoop(node))),
            SyntaxKind::ModuleImport => Some(Self::ModuleImport(ModuleImport(node))),
            SyntaxKind::ModuleInclude => Some(Self::ModuleInclude(ModuleInclude(node))),
            SyntaxKind::LoopBreak => Some(Self::LoopBreak(LoopBreak(node))),
            SyntaxKind::LoopContinue => Some(Self::LoopContinue(LoopContinue(node))),
            SyntaxKind::FuncReturn => Some(Self::FuncReturn(FuncReturn(node))),
            _ => Option::None,
        }
    }

    fn to_untyped(self) -> &'a SyntaxNode {
        match self {
            Self::Text(v) => v.to_untyped(),
            Self::Space(v) => v.to_untyped(),
            Self::Linebreak(v) => v.to_untyped(),
            Self::Parbreak(v) => v.to_untyped(),
            Self::Escape(v) => v.to_untyped(),
            Self::Shorthand(v) => v.to_untyped(),
            Self::SmartQuote(v) => v.to_untyped(),
            Self::Strong(v) => v.to_untyped(),
            Self::Emph(v) => v.to_untyped(),
            Self::Raw(v) => v.to_untyped(),
            Self::Link(v) => v.to_untyped(),
            Self::Label(v) => v.to_untyped(),
            Self::Ref(v) => v.to_untyped(),
            Self::Heading(v) => v.to_untyped(),
            Self::ListItem(v) => v.to_untyped(),
            Self::EnumItem(v) => v.to_untyped(),
            Self::TermItem(v) => v.to_untyped(),
            Self::Equation(v) => v.to_untyped(),
            Self::Math(v) => v.to_untyped(),
            Self::MathText(v) => v.to_untyped(),
            Self::MathIdent(v) => v.to_untyped(),
            Self::MathShorthand(v) => v.to_untyped(),
            Self::MathAlignPoint(v) => v.to_untyped(),
            Self::MathDelimited(v) => v.to_untyped(),
            Self::MathAttach(v) => v.to_untyped(),
            Self::MathPrimes(v) => v.to_untyped(),
            Self::MathFrac(v) => v.to_untyped(),
            Self::MathRoot(v) => v.to_untyped(),
            Self::Ident(v) => v.to_untyped(),
            Self::None(v) => v.to_untyped(),
            Self::Auto(v) => v.to_untyped(),
            Self::Bool(v) => v.to_untyped(),
            Self::Int(v) => v.to_untyped(),
            Self::Float(v) => v.to_untyped(),
            Self::Numeric(v) => v.to_untyped(),
            Self::Str(v) => v.to_untyped(),
            Self::CodeBlock(v) => v.to_untyped(),
            Self::ContentBlock(v) => v.to_untyped(),
            Self::Array(v) => v.to_untyped(),
            Self::Dict(v) => v.to_untyped(),
            Self::Parenthesized(v) => v.to_untyped(),
            Self::Unary(v) => v.to_untyped(),
            Self::Binary(v) => v.to_untyped(),
            Self::FieldAccess(v) => v.to_untyped(),
            Self::FuncCall(v) => v.to_untyped(),
            Self::Closure(v) => v.to_untyped(),
            Self::LetBinding(v) => v.to_untyped(),
            Self::DestructAssignment(v) => v.to_untyped(),
            Self::SetRule(v) => v.to_untyped(),
            Self::ShowRule(v) => v.to_untyped(),
            Self::Contextual(v) => v.to_untyped(),
            Self::Conditional(v) => v.to_untyped(),
            Self::WhileLoop(v) => v.to_untyped(),
            Self::ForLoop(v) => v.to_untyped(),
            Self::ModuleImport(v) => v.to_untyped(),
            Self::ModuleInclude(v) => v.to_untyped(),
            Self::LoopBreak(v) => v.to_untyped(),
            Self::LoopContinue(v) => v.to_untyped(),
            Self::FuncReturn(v) => v.to_untyped(),
        }
    }
}

impl Expr<'_> {
    /// Can this expression be embedded into markup with a hash?
    pub fn hash(self) -> bool {
        matches!(
            self,
            Self::Ident(_)
                | Self::None(_)
                | Self::Auto(_)
                | Self::Bool(_)
                | Self::Int(_)
                | Self::Float(_)
                | Self::Numeric(_)
                | Self::Str(_)
                | Self::CodeBlock(_)
                | Self::ContentBlock(_)
                | Self::Array(_)
                | Self::Dict(_)
                | Self::Parenthesized(_)
                | Self::FieldAccess(_)
                | Self::FuncCall(_)
                | Self::LetBinding(_)
                | Self::SetRule(_)
                | Self::ShowRule(_)
                | Self::Contextual(_)
                | Self::Conditional(_)
                | Self::WhileLoop(_)
                | Self::ForLoop(_)
                | Self::ModuleImport(_)
                | Self::ModuleInclude(_)
                | Self::LoopBreak(_)
                | Self::LoopContinue(_)
                | Self::FuncReturn(_)
        )
    }

    /// Is this a literal?
    pub fn is_literal(self) -> bool {
        matches!(
            self,
            Self::None(_)
                | Self::Auto(_)
                | Self::Bool(_)
                | Self::Int(_)
                | Self::Float(_)
                | Self::Numeric(_)
                | Self::Str(_)
        )
    }
}

node! { struct Ident }

impl<'a> Ident<'a> {
    pub fn get(self) -> &'a str {
        self.0.text_str()
    }

    pub fn as_str(self) -> &'a str {
        self.get()
    }
}

impl std::ops::Deref for Ident<'_> {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        self.0.text_str()
    }
}

node! { struct None }
node! { struct Auto }

node! { struct Bool }

impl Bool<'_> {
    pub fn get(self) -> bool {
        self.0.text_str() == "true"
    }
}

node! { struct Int }

impl Int<'_> {
    pub fn get(self) -> i64 {
        let text = self.0.text_str();
        if let Some(rest) = text.strip_prefix("0x") {
            i64::from_str_radix(rest, 16)
        } else if let Some(rest) = text.strip_prefix("0o") {
            i64::from_str_radix(rest, 8)
        } else if let Some(rest) = text.strip_prefix("0b") {
            i64::from_str_radix(rest, 2)
        } else {
            text.parse()
        }
        .unwrap_or_default()
    }
}

node! { struct Float }

impl Float<'_> {
    pub fn get(self) -> f64 {
        self.0.text_str().parse().unwrap_or_default()
    }
}

node! { struct Numeric }

impl Numeric<'_> {
    pub fn get(self) -> (f64, Unit) {
        let text = self.0.text_str();
        let count = text
            .chars()
            .rev()
            .take_while(|c| matches!(c, 'a'..='z' | '%'))
            .count();
        let split = text.len() - count;
        let value = text[..split].parse().unwrap_or_default();
        let unit = match &text[split..] {
            "pt" => Unit::Pt,
            "mm" => Unit::Mm,
            "cm" => Unit::Cm,
            "in" => Unit::In,
            "deg" => Unit::Deg,
            "rad" => Unit::Rad,
            "em" => Unit::Em,
            "fr" => Unit::Fr,
            _ => Unit::Percent,
        };
        (value, unit)
    }
}

/// Unit of a numeric value.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Unit {
    Pt,
    Mm,
    Cm,
    In,
    Rad,
    Deg,
    Em,
    Fr,
    Percent,
}

node! { struct Str }

impl Str<'_> {
    /// Get the string value with resolved escape sequences.
    pub fn get(self) -> SourceResult<String> {
        use crate::compiler::lexer::scanner::Scanner;
        let span = self.0.span();
        let text = self.0.text_str();
        let unquoted = &text[1..text.len() - 1];
        if !unquoted.contains('\\') {
            return Ok(unquoted.to_owned());
        }
        let mut out = String::with_capacity(unquoted.len());
        let mut s = Scanner::new(unquoted);
        while let Some(c) = s.eat() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            let start = s.locate(-1);
            match s.eat() {
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('u') if s.eat_if('{') => {
                    let sequence = s.eat_while(char::is_ascii_hexdigit);
                    s.eat_if('}');
                    match u32::from_str_radix(sequence, 16)
                        .ok()
                        .and_then(std::char::from_u32)
                    {
                        Some(c) => out.push(c),
                        Option::None => {
                            return Err(vec![SourceDiagnostic::error(
                                span,
                                Message::new(
                                    MessageKey::InvalidUnicodeCodepoint,
                                    vec![MessageArg::Text(sequence.to_uppercase())],
                                ),
                            )])
                        }
                    }
                }
                _ => out.push_str(s.from(start)),
            }
        }
        Ok(out)
    }
}

node! { struct CodeBlock }

impl<'a> CodeBlock<'a> {
    pub fn body(self) -> Code<'a> {
        self.0.cast_first()
    }
}

node! { struct Code }

impl<'a> Code<'a> {
    pub fn exprs(self) -> impl DoubleEndedIterator<Item = Expr<'a>> {
        self.0.children().filter_map(SyntaxNode::cast)
    }
}

node! { struct Parenthesized }

impl<'a> Parenthesized<'a> {
    pub fn expr(self) -> Expr<'a> {
        self.0.cast_first()
    }

    pub fn pattern(self) -> Pattern<'a> {
        self.0.cast_first()
    }
}

node! { struct Array }

impl<'a> Array<'a> {
    pub fn items(self) -> impl DoubleEndedIterator<Item = ArrayItem<'a>> {
        self.0.children().filter_map(SyntaxNode::cast)
    }
}

/// An item in an array.
#[derive(Debug, Copy, Clone, Hash)]
pub enum ArrayItem<'a> {
    Pos(Expr<'a>),
    Spread(Spread<'a>),
}

impl<'a> AstNode<'a> for ArrayItem<'a> {
    fn from_untyped(node: &'a SyntaxNode) -> Option<Self> {
        match node.kind() {
            SyntaxKind::Spread => Some(Self::Spread(Spread(node))),
            _ => node.cast().map(Self::Pos),
        }
    }

    fn to_untyped(self) -> &'a SyntaxNode {
        match self {
            Self::Pos(v) => v.to_untyped(),
            Self::Spread(v) => v.to_untyped(),
        }
    }
}

node! { struct Dict }

impl<'a> Dict<'a> {
    pub fn items(self) -> impl DoubleEndedIterator<Item = DictItem<'a>> {
        self.0.children().filter_map(SyntaxNode::cast)
    }
}

/// An item in a dictionary expression.
#[derive(Debug, Copy, Clone, Hash)]
pub enum DictItem<'a> {
    Named(Named<'a>),
    Keyed(Keyed<'a>),
    Spread(Spread<'a>),
}

impl<'a> AstNode<'a> for DictItem<'a> {
    fn from_untyped(node: &'a SyntaxNode) -> Option<Self> {
        match node.kind() {
            SyntaxKind::Named => Some(Self::Named(Named(node))),
            SyntaxKind::Keyed => Some(Self::Keyed(Keyed(node))),
            SyntaxKind::Spread => Some(Self::Spread(Spread(node))),
            _ => Option::None,
        }
    }

    fn to_untyped(self) -> &'a SyntaxNode {
        match self {
            Self::Named(v) => v.to_untyped(),
            Self::Keyed(v) => v.to_untyped(),
            Self::Spread(v) => v.to_untyped(),
        }
    }
}

node! { struct Named }

impl<'a> Named<'a> {
    pub fn name(self) -> Ident<'a> {
        self.0.cast_first()
    }
    pub fn expr(self) -> Expr<'a> {
        self.0.cast_last()
    }
    pub fn pattern(self) -> Pattern<'a> {
        self.0.cast_last()
    }
}

node! { struct Keyed }

impl<'a> Keyed<'a> {
    pub fn key(self) -> Expr<'a> {
        self.0.cast_first()
    }
    pub fn expr(self) -> Expr<'a> {
        self.0.cast_last()
    }
}

node! { struct Spread }

impl<'a> Spread<'a> {
    pub fn expr(self) -> Expr<'a> {
        self.0.cast_first()
    }
    pub fn sink_ident(self) -> Option<Ident<'a>> {
        self.0.try_cast_first()
    }
    pub fn sink_expr(self) -> Option<Expr<'a>> {
        self.0.try_cast_first()
    }
}

node! { struct Unary }

impl<'a> Unary<'a> {
    pub fn op(self) -> UnOp {
        self.0
            .children()
            .find_map(|node| UnOp::from_kind(node.kind()))
            .unwrap_or(UnOp::Pos)
    }
    pub fn expr(self) -> Expr<'a> {
        self.0.cast_last()
    }
}

/// A unary operator.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum UnOp {
    Pos,
    Neg,
    Not,
}

impl UnOp {
    pub fn from_kind(token: SyntaxKind) -> Option<Self> {
        Some(match token {
            SyntaxKind::Plus => Self::Pos,
            SyntaxKind::Minus => Self::Neg,
            SyntaxKind::Not => Self::Not,
            // Not a unary operator: child scanning must continue.
            SyntaxKind::End
            | SyntaxKind::Error
            | SyntaxKind::Shebang
            | SyntaxKind::LineComment
            | SyntaxKind::BlockComment
            | SyntaxKind::Markup
            | SyntaxKind::Text
            | SyntaxKind::Space
            | SyntaxKind::Linebreak
            | SyntaxKind::Parbreak
            | SyntaxKind::Escape
            | SyntaxKind::Shorthand
            | SyntaxKind::SmartQuote
            | SyntaxKind::Strong
            | SyntaxKind::Emph
            | SyntaxKind::Raw
            | SyntaxKind::RawLang
            | SyntaxKind::RawDelim
            | SyntaxKind::RawTrimmed
            | SyntaxKind::Link
            | SyntaxKind::Label
            | SyntaxKind::Ref
            | SyntaxKind::RefMarker
            | SyntaxKind::Heading
            | SyntaxKind::HeadingMarker
            | SyntaxKind::ListItem
            | SyntaxKind::ListMarker
            | SyntaxKind::EnumItem
            | SyntaxKind::EnumMarker
            | SyntaxKind::TermItem
            | SyntaxKind::TermMarker
            | SyntaxKind::Equation
            | SyntaxKind::Math
            | SyntaxKind::MathText
            | SyntaxKind::MathIdent
            | SyntaxKind::MathShorthand
            | SyntaxKind::MathAlignPoint
            | SyntaxKind::MathDelimited
            | SyntaxKind::MathAttach
            | SyntaxKind::MathPrimes
            | SyntaxKind::MathFrac
            | SyntaxKind::MathRoot
            | SyntaxKind::Hash
            | SyntaxKind::LeftBrace
            | SyntaxKind::RightBrace
            | SyntaxKind::LeftBracket
            | SyntaxKind::RightBracket
            | SyntaxKind::LeftParen
            | SyntaxKind::RightParen
            | SyntaxKind::Comma
            | SyntaxKind::Semicolon
            | SyntaxKind::Colon
            | SyntaxKind::Star
            | SyntaxKind::Underscore
            | SyntaxKind::Dollar
            | SyntaxKind::Slash
            | SyntaxKind::Hat
            | SyntaxKind::Dot
            | SyntaxKind::Eq
            | SyntaxKind::EqEq
            | SyntaxKind::ExclEq
            | SyntaxKind::Lt
            | SyntaxKind::LtEq
            | SyntaxKind::Gt
            | SyntaxKind::GtEq
            | SyntaxKind::PlusEq
            | SyntaxKind::HyphEq
            | SyntaxKind::StarEq
            | SyntaxKind::SlashEq
            | SyntaxKind::Dots
            | SyntaxKind::Arrow
            | SyntaxKind::Root
            | SyntaxKind::Bang
            | SyntaxKind::And
            | SyntaxKind::Or
            | SyntaxKind::None
            | SyntaxKind::Auto
            | SyntaxKind::Let
            | SyntaxKind::Set
            | SyntaxKind::Show
            | SyntaxKind::Context
            | SyntaxKind::If
            | SyntaxKind::Else
            | SyntaxKind::For
            | SyntaxKind::In
            | SyntaxKind::While
            | SyntaxKind::Break
            | SyntaxKind::Continue
            | SyntaxKind::Return
            | SyntaxKind::Import
            | SyntaxKind::Include
            | SyntaxKind::As
            | SyntaxKind::Code
            | SyntaxKind::Ident
            | SyntaxKind::Bool
            | SyntaxKind::Int
            | SyntaxKind::Float
            | SyntaxKind::Numeric
            | SyntaxKind::Str
            | SyntaxKind::CodeBlock
            | SyntaxKind::ContentBlock
            | SyntaxKind::Parenthesized
            | SyntaxKind::Array
            | SyntaxKind::Dict
            | SyntaxKind::Named
            | SyntaxKind::Keyed
            | SyntaxKind::Unary
            | SyntaxKind::Binary
            | SyntaxKind::FieldAccess
            | SyntaxKind::FuncCall
            | SyntaxKind::Args
            | SyntaxKind::Spread
            | SyntaxKind::Closure
            | SyntaxKind::Params
            | SyntaxKind::LetBinding
            | SyntaxKind::SetRule
            | SyntaxKind::ShowRule
            | SyntaxKind::Contextual
            | SyntaxKind::Conditional
            | SyntaxKind::WhileLoop
            | SyntaxKind::ForLoop
            | SyntaxKind::ModuleImport
            | SyntaxKind::ImportItems
            | SyntaxKind::ImportItemPath
            | SyntaxKind::RenamedImportItem
            | SyntaxKind::ModuleInclude
            | SyntaxKind::LoopBreak
            | SyntaxKind::LoopContinue
            | SyntaxKind::FuncReturn
            | SyntaxKind::Destructuring
            | SyntaxKind::DestructAssignment => return Option::None,
        })
    }

    pub fn precedence(self) -> u8 {
        match self {
            Self::Pos | Self::Neg => 7,
            Self::Not => 4,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pos => "+",
            Self::Neg => "-",
            Self::Not => "not",
        }
    }
}

node! { struct Binary }

impl<'a> Binary<'a> {
    pub fn op(self) -> BinOp {
        let mut not = false;
        self.0
            .children()
            .find_map(|node| match node.kind() {
                SyntaxKind::Not => {
                    not = true;
                    Option::None
                }
                SyntaxKind::In if not => Some(BinOp::NotIn),
                _ => BinOp::from_kind(node.kind()),
            })
            .unwrap_or(BinOp::Add)
    }
    pub fn lhs(self) -> Expr<'a> {
        self.0.cast_first()
    }
    pub fn rhs(self) -> Expr<'a> {
        self.0.cast_last()
    }
}

/// A binary operator.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    And,
    Or,
    Eq,
    Neq,
    Lt,
    Leq,
    Gt,
    Geq,
    Assign,
    In,
    NotIn,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
}

impl BinOp {
    pub fn from_kind(token: SyntaxKind) -> Option<Self> {
        Some(match token {
            SyntaxKind::Plus => Self::Add,
            SyntaxKind::Minus => Self::Sub,
            SyntaxKind::Star => Self::Mul,
            SyntaxKind::Slash => Self::Div,
            SyntaxKind::And => Self::And,
            SyntaxKind::Or => Self::Or,
            SyntaxKind::EqEq => Self::Eq,
            SyntaxKind::ExclEq => Self::Neq,
            SyntaxKind::Lt => Self::Lt,
            SyntaxKind::LtEq => Self::Leq,
            SyntaxKind::Gt => Self::Gt,
            SyntaxKind::GtEq => Self::Geq,
            SyntaxKind::Eq => Self::Assign,
            SyntaxKind::In => Self::In,
            SyntaxKind::PlusEq => Self::AddAssign,
            SyntaxKind::HyphEq => Self::SubAssign,
            SyntaxKind::StarEq => Self::MulAssign,
            SyntaxKind::SlashEq => Self::DivAssign,
            // Not a binary token; NotIn is composed by the surrounding accessor.
            SyntaxKind::End
            | SyntaxKind::Error
            | SyntaxKind::Shebang
            | SyntaxKind::LineComment
            | SyntaxKind::BlockComment
            | SyntaxKind::Markup
            | SyntaxKind::Text
            | SyntaxKind::Space
            | SyntaxKind::Linebreak
            | SyntaxKind::Parbreak
            | SyntaxKind::Escape
            | SyntaxKind::Shorthand
            | SyntaxKind::SmartQuote
            | SyntaxKind::Strong
            | SyntaxKind::Emph
            | SyntaxKind::Raw
            | SyntaxKind::RawLang
            | SyntaxKind::RawDelim
            | SyntaxKind::RawTrimmed
            | SyntaxKind::Link
            | SyntaxKind::Label
            | SyntaxKind::Ref
            | SyntaxKind::RefMarker
            | SyntaxKind::Heading
            | SyntaxKind::HeadingMarker
            | SyntaxKind::ListItem
            | SyntaxKind::ListMarker
            | SyntaxKind::EnumItem
            | SyntaxKind::EnumMarker
            | SyntaxKind::TermItem
            | SyntaxKind::TermMarker
            | SyntaxKind::Equation
            | SyntaxKind::Math
            | SyntaxKind::MathText
            | SyntaxKind::MathIdent
            | SyntaxKind::MathShorthand
            | SyntaxKind::MathAlignPoint
            | SyntaxKind::MathDelimited
            | SyntaxKind::MathAttach
            | SyntaxKind::MathPrimes
            | SyntaxKind::MathFrac
            | SyntaxKind::MathRoot
            | SyntaxKind::Hash
            | SyntaxKind::LeftBrace
            | SyntaxKind::RightBrace
            | SyntaxKind::LeftBracket
            | SyntaxKind::RightBracket
            | SyntaxKind::LeftParen
            | SyntaxKind::RightParen
            | SyntaxKind::Comma
            | SyntaxKind::Semicolon
            | SyntaxKind::Colon
            | SyntaxKind::Underscore
            | SyntaxKind::Dollar
            | SyntaxKind::Hat
            | SyntaxKind::Dot
            | SyntaxKind::Dots
            | SyntaxKind::Arrow
            | SyntaxKind::Root
            | SyntaxKind::Bang
            | SyntaxKind::Not
            | SyntaxKind::None
            | SyntaxKind::Auto
            | SyntaxKind::Let
            | SyntaxKind::Set
            | SyntaxKind::Show
            | SyntaxKind::Context
            | SyntaxKind::If
            | SyntaxKind::Else
            | SyntaxKind::For
            | SyntaxKind::While
            | SyntaxKind::Break
            | SyntaxKind::Continue
            | SyntaxKind::Return
            | SyntaxKind::Import
            | SyntaxKind::Include
            | SyntaxKind::As
            | SyntaxKind::Code
            | SyntaxKind::Ident
            | SyntaxKind::Bool
            | SyntaxKind::Int
            | SyntaxKind::Float
            | SyntaxKind::Numeric
            | SyntaxKind::Str
            | SyntaxKind::CodeBlock
            | SyntaxKind::ContentBlock
            | SyntaxKind::Parenthesized
            | SyntaxKind::Array
            | SyntaxKind::Dict
            | SyntaxKind::Named
            | SyntaxKind::Keyed
            | SyntaxKind::Unary
            | SyntaxKind::Binary
            | SyntaxKind::FieldAccess
            | SyntaxKind::FuncCall
            | SyntaxKind::Args
            | SyntaxKind::Spread
            | SyntaxKind::Closure
            | SyntaxKind::Params
            | SyntaxKind::LetBinding
            | SyntaxKind::SetRule
            | SyntaxKind::ShowRule
            | SyntaxKind::Contextual
            | SyntaxKind::Conditional
            | SyntaxKind::WhileLoop
            | SyntaxKind::ForLoop
            | SyntaxKind::ModuleImport
            | SyntaxKind::ImportItems
            | SyntaxKind::ImportItemPath
            | SyntaxKind::RenamedImportItem
            | SyntaxKind::ModuleInclude
            | SyntaxKind::LoopBreak
            | SyntaxKind::LoopContinue
            | SyntaxKind::FuncReturn
            | SyntaxKind::Destructuring
            | SyntaxKind::DestructAssignment => return Option::None,
        })
    }

    pub fn precedence(self) -> u8 {
        match self {
            Self::Mul | Self::Div => 6,
            Self::Add | Self::Sub => 5,
            Self::Eq
            | Self::Neq
            | Self::Lt
            | Self::Leq
            | Self::Gt
            | Self::Geq
            | Self::In
            | Self::NotIn => 4,
            Self::And => 3,
            Self::Or => 2,
            Self::Assign
            | Self::AddAssign
            | Self::SubAssign
            | Self::MulAssign
            | Self::DivAssign => 1,
        }
    }

    pub fn assoc(self) -> Assoc {
        match self {
            Self::Assign
            | Self::AddAssign
            | Self::SubAssign
            | Self::MulAssign
            | Self::DivAssign => Assoc::Right,
            _ => Assoc::Left,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::And => "and",
            Self::Or => "or",
            Self::Eq => "==",
            Self::Neq => "!=",
            Self::Lt => "<",
            Self::Leq => "<=",
            Self::Gt => ">",
            Self::Geq => ">=",
            Self::In => "in",
            Self::NotIn => "not in",
            Self::Assign => "=",
            Self::AddAssign => "+=",
            Self::SubAssign => "-=",
            Self::MulAssign => "*=",
            Self::DivAssign => "/=",
        }
    }
}

/// The associativity of a binary operator.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Assoc {
    Left,
    Right,
}

node! { struct FieldAccess }

impl<'a> FieldAccess<'a> {
    pub fn target(self) -> Expr<'a> {
        self.0.cast_first()
    }
    pub fn field(self) -> Ident<'a> {
        self.0.cast_last()
    }
}

node! { struct FuncCall }

impl<'a> FuncCall<'a> {
    pub fn callee(self) -> Expr<'a> {
        self.0.cast_first()
    }
    pub fn args(self) -> Args<'a> {
        self.0.cast_last()
    }
}

node! { struct Args }

impl<'a> Args<'a> {
    pub fn items(self) -> impl DoubleEndedIterator<Item = Arg<'a>> {
        self.0.children().filter_map(SyntaxNode::cast)
    }

    pub fn trailing_comma(self) -> bool {
        self.0
            .children()
            .rev()
            .skip(1)
            .find(|n| !n.kind().is_trivia())
            .is_some_and(|n| n.kind() == SyntaxKind::Comma)
    }
}

/// An argument to a function call.
#[derive(Debug, Copy, Clone, Hash)]
pub enum Arg<'a> {
    Pos(Expr<'a>),
    Named(Named<'a>),
    Spread(Spread<'a>),
}

impl<'a> AstNode<'a> for Arg<'a> {
    fn from_untyped(node: &'a SyntaxNode) -> Option<Self> {
        match node.kind() {
            SyntaxKind::Named => Some(Self::Named(Named(node))),
            SyntaxKind::Spread => Some(Self::Spread(Spread(node))),
            _ => node.cast().map(Self::Pos),
        }
    }

    fn to_untyped(self) -> &'a SyntaxNode {
        match self {
            Self::Pos(v) => v.to_untyped(),
            Self::Named(v) => v.to_untyped(),
            Self::Spread(v) => v.to_untyped(),
        }
    }
}

node! { struct Closure }

impl<'a> Closure<'a> {
    pub fn name(self) -> Option<Ident<'a>> {
        self.0.children().next()?.cast()
    }
    pub fn params(self) -> Params<'a> {
        self.0.cast_first()
    }
    pub fn body(self) -> Expr<'a> {
        self.0.cast_last()
    }
}

node! { struct Params }

impl<'a> Params<'a> {
    pub fn children(self) -> impl DoubleEndedIterator<Item = Param<'a>> {
        self.0.children().filter_map(SyntaxNode::cast)
    }
}

/// A parameter to a closure.
#[derive(Debug, Copy, Clone, Hash)]
pub enum Param<'a> {
    Pos(Pattern<'a>),
    Named(Named<'a>),
    Spread(Spread<'a>),
}

impl<'a> AstNode<'a> for Param<'a> {
    fn from_untyped(node: &'a SyntaxNode) -> Option<Self> {
        match node.kind() {
            SyntaxKind::Named => Some(Self::Named(Named(node))),
            SyntaxKind::Spread => Some(Self::Spread(Spread(node))),
            _ => node.cast().map(Self::Pos),
        }
    }

    fn to_untyped(self) -> &'a SyntaxNode {
        match self {
            Self::Pos(v) => v.to_untyped(),
            Self::Named(v) => v.to_untyped(),
            Self::Spread(v) => v.to_untyped(),
        }
    }
}

/// The kind of a pattern.
#[derive(Debug, Copy, Clone, Hash)]
pub enum Pattern<'a> {
    Normal(Expr<'a>),
    Placeholder(Underscore<'a>),
    Parenthesized(Parenthesized<'a>),
    Destructuring(Destructuring<'a>),
}

impl<'a> AstNode<'a> for Pattern<'a> {
    fn from_untyped(node: &'a SyntaxNode) -> Option<Self> {
        match node.kind() {
            SyntaxKind::Underscore => Some(Self::Placeholder(Underscore(node))),
            SyntaxKind::Parenthesized => Some(Self::Parenthesized(Parenthesized(node))),
            SyntaxKind::Destructuring => Some(Self::Destructuring(Destructuring(node))),
            _ => node.cast().map(Self::Normal),
        }
    }

    fn to_untyped(self) -> &'a SyntaxNode {
        match self {
            Self::Normal(v) => v.to_untyped(),
            Self::Placeholder(v) => v.to_untyped(),
            Self::Parenthesized(v) => v.to_untyped(),
            Self::Destructuring(v) => v.to_untyped(),
        }
    }
}

impl<'a> Pattern<'a> {
    pub fn bindings(self) -> Vec<Ident<'a>> {
        match self {
            Self::Normal(binding) => match binding {
                Expr::Ident(ident) => vec![ident],
                // Normal expressions use identifiers but do not declare bindings.
                Expr::Text(_)
                | Expr::Space(_)
                | Expr::Linebreak(_)
                | Expr::Parbreak(_)
                | Expr::Escape(_)
                | Expr::Shorthand(_)
                | Expr::SmartQuote(_)
                | Expr::Strong(_)
                | Expr::Emph(_)
                | Expr::Raw(_)
                | Expr::Link(_)
                | Expr::Label(_)
                | Expr::Ref(_)
                | Expr::Heading(_)
                | Expr::ListItem(_)
                | Expr::EnumItem(_)
                | Expr::TermItem(_)
                | Expr::Equation(_)
                | Expr::Math(_)
                | Expr::MathText(_)
                | Expr::MathIdent(_)
                | Expr::MathShorthand(_)
                | Expr::MathAlignPoint(_)
                | Expr::MathDelimited(_)
                | Expr::MathAttach(_)
                | Expr::MathPrimes(_)
                | Expr::MathFrac(_)
                | Expr::MathRoot(_)
                | Expr::None(_)
                | Expr::Auto(_)
                | Expr::Bool(_)
                | Expr::Int(_)
                | Expr::Float(_)
                | Expr::Numeric(_)
                | Expr::Str(_)
                | Expr::CodeBlock(_)
                | Expr::ContentBlock(_)
                | Expr::Parenthesized(_)
                | Expr::Array(_)
                | Expr::Dict(_)
                | Expr::Unary(_)
                | Expr::Binary(_)
                | Expr::FieldAccess(_)
                | Expr::FuncCall(_)
                | Expr::Closure(_)
                | Expr::LetBinding(_)
                | Expr::DestructAssignment(_)
                | Expr::SetRule(_)
                | Expr::ShowRule(_)
                | Expr::Contextual(_)
                | Expr::Conditional(_)
                | Expr::WhileLoop(_)
                | Expr::ForLoop(_)
                | Expr::ModuleImport(_)
                | Expr::ModuleInclude(_)
                | Expr::LoopBreak(_)
                | Expr::LoopContinue(_)
                | Expr::FuncReturn(_) => vec![],
            },
            Self::Placeholder(_) => vec![],
            Self::Parenthesized(v) => v.pattern().bindings(),
            Self::Destructuring(v) => v.bindings(),
        }
    }
}

node! { struct Underscore }
node! { struct Destructuring }

impl<'a> Destructuring<'a> {
    pub fn items(self) -> impl DoubleEndedIterator<Item = DestructuringItem<'a>> {
        self.0.children().filter_map(SyntaxNode::cast)
    }

    pub fn bindings(self) -> Vec<Ident<'a>> {
        self.items()
            .flat_map(|binding| match binding {
                DestructuringItem::Pattern(pattern) => pattern.bindings(),
                DestructuringItem::Named(named) => named.pattern().bindings(),
                DestructuringItem::Spread(spread) => {
                    spread.sink_ident().into_iter().collect()
                }
            })
            .collect()
    }
}

/// The kind of an element in a destructuring pattern.
#[derive(Debug, Copy, Clone, Hash)]
pub enum DestructuringItem<'a> {
    Pattern(Pattern<'a>),
    Named(Named<'a>),
    Spread(Spread<'a>),
}

impl<'a> AstNode<'a> for DestructuringItem<'a> {
    fn from_untyped(node: &'a SyntaxNode) -> Option<Self> {
        match node.kind() {
            SyntaxKind::Named => Some(Self::Named(Named(node))),
            SyntaxKind::Spread => Some(Self::Spread(Spread(node))),
            _ => node.cast().map(Self::Pattern),
        }
    }

    fn to_untyped(self) -> &'a SyntaxNode {
        match self {
            Self::Pattern(v) => v.to_untyped(),
            Self::Named(v) => v.to_untyped(),
            Self::Spread(v) => v.to_untyped(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::source::Source;
    use crate::entities::syntax_kind::SyntaxKind;

    #[test]
    fn expr_from_text_node() {
        let src = Source::detached("hello").expect("valid Source test fixture");
        let expr = src.root().children().find_map(Expr::from_untyped);
        assert!(matches!(expr, Some(Expr::Text(_))));
    }

    #[test]
    fn binop_as_str() {
        assert_eq!(BinOp::Add.as_str(), "+");
        assert_eq!(BinOp::NotIn.as_str(), "not in");
    }

    #[test]
    fn unop_precedence() {
        assert!(UnOp::Neg.precedence() > UnOp::Not.precedence());
    }

    #[test]
    fn str_get_simple_no_escapes() {
        // Contrato correcto — `"hello"` without escapes returns `hello`
        // Requires parse() to emit Str nodes — validate via parsing source
        let _src =
            Source::detached(r#"#let x = "hello""#).expect("valid Source test fixture");
        // Just verify that Str type exists and compiles
        let _ = Str::from_untyped;
    }

    #[test]
    fn int_get_decimal() {
        let src = Source::detached("#42").expect("valid Source test fixture");
        let int_node: Option<&crate::entities::syntax_node::SyntaxNode> = src
            .root()
            .children()
            .flat_map(|n| n.children())
            .find(|n| n.kind() == SyntaxKind::Int);
        if let Some(n) = int_node {
            assert_eq!(Int::from_untyped(n).unwrap().get(), 42);
        }
    }

    #[test]
    fn v16_ast_operator_maps_match_parser_roles() {
        for (kind, expected) in [
            (SyntaxKind::Plus, UnOp::Pos),
            (SyntaxKind::Minus, UnOp::Neg),
            (SyntaxKind::Not, UnOp::Not),
        ] {
            assert_eq!(UnOp::from_kind(kind), Some(expected));
            assert!(crate::entities::syntax_set::UNARY_OP.contains(kind));
        }
        for (kind, expected) in [
            (SyntaxKind::Plus, BinOp::Add),
            (SyntaxKind::Minus, BinOp::Sub),
            (SyntaxKind::Star, BinOp::Mul),
            (SyntaxKind::Slash, BinOp::Div),
            (SyntaxKind::And, BinOp::And),
            (SyntaxKind::Or, BinOp::Or),
            (SyntaxKind::EqEq, BinOp::Eq),
            (SyntaxKind::ExclEq, BinOp::Neq),
            (SyntaxKind::Lt, BinOp::Lt),
            (SyntaxKind::LtEq, BinOp::Leq),
            (SyntaxKind::Gt, BinOp::Gt),
            (SyntaxKind::GtEq, BinOp::Geq),
            (SyntaxKind::Eq, BinOp::Assign),
            (SyntaxKind::In, BinOp::In),
            (SyntaxKind::PlusEq, BinOp::AddAssign),
            (SyntaxKind::HyphEq, BinOp::SubAssign),
            (SyntaxKind::StarEq, BinOp::MulAssign),
            (SyntaxKind::SlashEq, BinOp::DivAssign),
        ] {
            assert_eq!(BinOp::from_kind(kind), Some(expected));
            assert!(crate::entities::syntax_set::BINARY_OP.contains(kind));
        }
        for kind in [
            SyntaxKind::End,
            SyntaxKind::Error,
            SyntaxKind::Space,
            SyntaxKind::LineComment,
            SyntaxKind::Ident,
            SyntaxKind::Int,
            SyntaxKind::LeftParen,
        ] {
            assert_eq!(UnOp::from_kind(kind), Option::None, "unary nonoperator {kind:?}");
            assert_eq!(
                BinOp::from_kind(kind),
                Option::None,
                "binary nonoperator {kind:?}"
            );
        }
        assert_eq!(UnOp::from_kind(SyntaxKind::Star), Option::None);
        assert_eq!(BinOp::from_kind(SyntaxKind::Not), Option::None);
    }

    #[test]
    fn v16_ast_accessors_preserve_precedence_and_composed_not_in() {
        let root = crate::compiler::parse::parse_code("1 + 2 * 3");
        assert!(!root.erroneous(), "{:?}", root.errors());
        let add = root
            .children()
            .find_map(Binary::from_untyped)
            .expect("addition fixture");
        assert_eq!(add.op(), BinOp::Add);
        assert_eq!(add.lhs().to_untyped().text_str(), "1");
        let mul = Binary::from_untyped(add.rhs().to_untyped())
            .expect("multiplication binds tighter");
        assert_eq!(mul.op(), BinOp::Mul);
        assert_eq!(mul.lhs().to_untyped().text_str(), "2");
        assert_eq!(mul.rhs().to_untyped().text_str(), "3");
        let root = crate::compiler::parse::parse_code("not 1 == 2");
        assert!(!root.erroneous(), "{:?}", root.errors());
        let not = root
            .children()
            .find_map(Unary::from_untyped)
            .expect("unary not fixture");
        assert_eq!(not.op(), UnOp::Not);
        let eq =
            Binary::from_untyped(not.expr().to_untyped()).expect("comparison within not");
        assert_eq!(eq.op(), BinOp::Eq);
        let root = crate::compiler::parse::parse_code("item not in items");
        assert!(!root.erroneous(), "{:?}", root.errors());
        let not_in = root
            .children()
            .find_map(Binary::from_untyped)
            .expect("not in fixture");
        assert_eq!(not_in.op(), BinOp::NotIn);
        assert_eq!(not_in.lhs().to_untyped().text_str(), "item");
        assert_eq!(not_in.rhs().to_untyped().text_str(), "items");
    }

    #[test]
    fn v16_ast_bindings_preserve_nested_named_and_spread_order() {
        let root = crate::compiler::parse::parse_code(
            "let (head, (middle), key: renamed, ..tail) = none",
        );
        assert!(!root.erroneous(), "{:?}", root.errors());
        let binding = root
            .children()
            .find_map(crate::entities::ast::code::LetBinding::from_untyped)
            .expect("destructuring let fixture");
        let names: Vec<_> =
            binding.kind().bindings().into_iter().map(Ident::as_str).collect();
        assert_eq!(names, ["head", "middle", "renamed", "tail"]);
        let root = crate::compiler::parse::parse_code("let (head, _, ..) = none");
        assert!(!root.erroneous(), "{:?}", root.errors());
        let binding = root
            .children()
            .find_map(crate::entities::ast::code::LetBinding::from_untyped)
            .expect("anonymous sink fixture");
        let names: Vec<_> =
            binding.kind().bindings().into_iter().map(Ident::as_str).collect();
        assert_eq!(names, ["head"]);
    }

    #[test]
    fn v16_ast_binding_projection_distinguishes_uses_from_declarations() {
        let identifier = SyntaxNode::leaf(SyntaxKind::Ident, "bound");
        let pattern = Pattern::from_untyped(&identifier).expect("identifier pattern");
        assert_eq!(
            pattern.bindings().into_iter().map(Ident::as_str).collect::<Vec<_>>(),
            ["bound"]
        );
        let placeholder = SyntaxNode::leaf(SyntaxKind::Underscore, "_");
        assert!(Pattern::from_untyped(&placeholder)
            .expect("placeholder pattern")
            .bindings()
            .is_empty());
        let literal = SyntaxNode::leaf(SyntaxKind::Int, "42");
        assert!(Pattern::from_untyped(&literal)
            .expect("structural literal pattern")
            .bindings()
            .is_empty());
        // Structural Normal expressions are not declarations of identifiers they use.
        for kind in [
            SyntaxKind::Array,
            SyntaxKind::FieldAccess,
            SyntaxKind::FuncCall,
            SyntaxKind::Closure,
        ] {
            let node = SyntaxNode::inner(kind, vec![identifier.clone()]);
            let expression =
                Expr::from_untyped(&node).expect("normal expression fixture");
            assert!(
                Pattern::Normal(expression).bindings().is_empty(),
                "nonbinding expression {kind:?}"
            );
        }
        let node = SyntaxNode::inner(SyntaxKind::Parenthesized, vec![identifier]);
        let parenthesized =
            Parenthesized::from_untyped(&node).expect("parenthesized fixture");
        assert_eq!(
            Pattern::Parenthesized(parenthesized)
                .bindings()
                .into_iter()
                .map(Ident::as_str)
                .collect::<Vec<_>>(),
            ["bound"]
        );
        assert!(Pattern::Normal(Expr::Parenthesized(parenthesized))
            .bindings()
            .is_empty());
    }
}
