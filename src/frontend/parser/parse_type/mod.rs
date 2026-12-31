use crate::frontend::error::parse_error::ParseResult;
use crate::frontend::lexer::token::{Token, TokenKind};
use crate::frontend::parser::Parser;
use crate::frontend::parser::ast::{ParsedBinding, Type};

#[cfg(test)]
mod tests;

pub(crate) fn parse_type<'a>(parser: &mut Parser<'a>) -> ParseResult<'a, Type<'a>> {
    // parse an atomic type
    let l_type = match parser.expect_many(&[
        TokenKind::IntType,
        TokenKind::FloatType,
        TokenKind::BoolType,
        TokenKind::TypeId,
        TokenKind::TypeParam,
        TokenKind::LParen,
    ])? {
        Token::IntType => Type::Int,
        Token::FloatType => Type::Float,
        Token::BoolType => Type::Bool,
        Token::TypeId(id) => {
            if parser.peek().kind() == TokenKind::LParen {
                parser.advance();
                let type_args = parser.nonempty_comma_list(parse_type)?;
                parser.expect(TokenKind::RParen)?;
                Type::TypeApp(id, type_args)
            } else {
                Type::TypeId(id)
            }
        }
        Token::TypeParam(id) => Type::TypeParam(id),
        Token::LParen => {
            let typ = parse_type(parser)?;
            parser.expect(TokenKind::RParen)?;
            typ
        }
        _ => unreachable!(),
    };

    // if we see an arrow, parse the right-hand side of the function type
    if parser.peek().kind() == TokenKind::Arrow {
        parser.advance();
        let r_type = parse_type(parser)?;
        return Ok(Type::Fn(Box::new(l_type), Box::new(r_type)));
    }

    // otherwise, there's no right-hand side
    Ok(l_type)
}

pub(super) fn parse_binding<'a>(parser: &mut Parser<'a>) -> ParseResult<'a, ParsedBinding<'a>> {
    let loc = parser.peek().offset;
    let id = parser.expect_id()?;
    parser.expect(TokenKind::Colon)?;
    let id_type = parse_type(parser)?;
    Ok(ParsedBinding::new(loc, id, id_type))
}

pub(super) fn parse_binding_list<'a>(
    parser: &mut Parser<'a>,
) -> ParseResult<'a, Vec<ParsedBinding<'a>>> {
    parser.expect(TokenKind::LParen)?;

    let bindings = parser.comma_list(TokenKind::RParen, parse_binding)?;

    parser.expect(TokenKind::RParen)?;
    Ok(bindings)
}
