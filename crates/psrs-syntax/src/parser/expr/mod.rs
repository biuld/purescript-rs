mod atom;
mod compound;
mod pattern;
mod qualified;

use crate::{LayoutTokenKind, RawTokenKind};
use psrs_cst::{CstName, Expr, ExprKind};
use psrs_span::TextRange;

use super::{ParseError, Parser};

impl<'a> Parser<'a> {
    pub(crate) fn parse_expression(&mut self, min_precedence: u8) -> Result<Expr, ParseError> {
        self.parse_expression_impl(min_precedence, true, false, true)
    }

    fn parse_expression_impl(
        &mut self,
        min_precedence: u8,
        allow_backtick: bool,
        allow_section: bool,
        allow_annotation: bool,
    ) -> Result<Expr, ParseError> {
        let mut left = self.parse_application()?;
        loop {
            if allow_backtick && self.at_raw(&RawTokenKind::Backtick) {
                let precedence = 4;
                if precedence < min_precedence {
                    break;
                }
                let open_backtick_span = self.bump().span;
                let function = self.parse_expression_impl(0, false, false, false)?;
                let close_backtick_span = self.consume_raw(RawTokenKind::Backtick)?.span;
                let right = self.parse_expression_impl(
                    precedence + 1,
                    true,
                    allow_section,
                    allow_annotation,
                )?;
                let span = TextRange::new(left.span.start, right.span.end);
                left = Expr {
                    kind: ExprKind::Backtick {
                        left: Box::new(left),
                        open_backtick_span,
                        function: Box::new(function),
                        close_backtick_span,
                        right: Box::new(right),
                    },
                    span,
                };
                continue;
            }
            if let Some((operator, precedence, tokens)) = self.qualified_operator() {
                if precedence < min_precedence {
                    break;
                }
                for _ in 0..tokens {
                    self.bump();
                }
                let right = self.parse_expression_impl(
                    precedence + 1,
                    allow_backtick,
                    allow_section,
                    allow_annotation,
                )?;
                let span = TextRange::new(left.span.start, right.span.end);
                left = Expr {
                    kind: ExprKind::Operator {
                        operator,
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                    span,
                };
                continue;
            }
            let (operator, operator_span) = match &self.current().kind {
                LayoutTokenKind::Raw(RawTokenKind::Operator(operator)) if operator != "@" => {
                    (operator.clone(), self.current().span)
                }
                LayoutTokenKind::Raw(RawTokenKind::Colon) => (":".to_owned(), self.current().span),
                LayoutTokenKind::Raw(RawTokenKind::DotDot) => {
                    ("..".to_owned(), self.current().span)
                }
                LayoutTokenKind::Raw(RawTokenKind::Backslash) => {
                    ("\\".to_owned(), self.current().span)
                }
                _ => break,
            };
            let precedence = precedence(&operator);
            if precedence < min_precedence {
                break;
            }
            if allow_section && self.peek(1).kind == LayoutTokenKind::Raw(RawTokenKind::RParen) {
                break;
            }
            self.bump();
            let right = self.parse_expression_impl(
                precedence + 1,
                allow_backtick,
                allow_section,
                allow_annotation,
            )?;
            let span = TextRange::new(left.span.start, right.span.end);
            left = Expr {
                kind: ExprKind::Operator {
                    operator: CstName::new(operator, operator_span),
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        if allow_annotation && min_precedence == 0 && self.at_raw(&RawTokenKind::DoubleColon) {
            let double_colon_span = self.bump().span;
            let type_expr = self.parse_type()?;
            let span = TextRange::new(left.span.start, type_expr.span.end);
            left = Expr {
                kind: ExprKind::Typed {
                    expression: Box::new(left),
                    double_colon_span,
                    type_expr,
                },
                span,
            };
        }
        Ok(left)
    }
}

fn precedence(operator: &str) -> u8 {
    match operator {
        ".." => 9,
        "||" => 1,
        "&&" => 2,
        "==" | "/=" | "<" | ">" | "<=" | ">=" => 3,
        "+" | "-" | "<>" => 4,
        "*" | "/" | "%" => 5,
        ":" => 6,
        _ => 4,
    }
}
