use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use replace_with::replace_with_or_abort;
use syn::{parse_macro_input, punctuated::Punctuated};

#[proc_macro]
pub fn safe_math(tokens: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let mut block = parse_macro_input!(tokens as syn::Block);
    expand_block(&mut block);
    block.to_token_stream().into()
}

#[enumflags2::bitflags]
#[derive(Clone, Copy)]
#[repr(u8)]
#[allow(clippy::enum_variant_names)]
enum CheckedOp {
    CheckedAdd,
    CheckedSub,
    CheckedMul,
    CheckedDiv,
}

impl CheckedOp {
    fn from_bin_op(bin_op: syn::BinOp) -> Option<Self> {
        match bin_op {
            syn::BinOp::Add(_) => Some(CheckedOp::CheckedAdd),
            syn::BinOp::Sub(_) => Some(CheckedOp::CheckedSub),
            syn::BinOp::Mul(_) => Some(CheckedOp::CheckedMul),
            syn::BinOp::Div(_) => Some(CheckedOp::CheckedDiv),
            _ => None,
        }
    }

    fn method_name(&self) -> &'static str {
        match self {
            Self::CheckedAdd => "checked_add",
            Self::CheckedSub => "checked_sub",
            Self::CheckedMul => "checked_mul",
            Self::CheckedDiv => "checked_div",
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::CheckedAdd => "CheckedAdd",
            Self::CheckedSub => "CheckedSub",
            Self::CheckedMul => "CheckedMul",
            Self::CheckedDiv => "CheckedDiv",
        }
    }
}

fn expand_block(block: &mut syn::Block) {
    traverse_block(block);

    let use_item = build_use_item();
    block
        .stmts
        .insert(0, syn::Stmt::Item(syn::Item::Use(use_item)));
}

fn traverse_block(block: &mut syn::Block) {
    block.stmts.iter_mut().for_each(traverse_stmt);
}

fn traverse_stmt(stmt: &mut syn::Stmt) {
    match stmt {
        syn::Stmt::Local(syn::Local {
            init: Some(init), ..
        }) => traverse_expr(&mut init.expr),
        syn::Stmt::Expr(expr, _) => traverse_expr(expr),
        syn::Stmt::Local(syn::Local { init: None, .. })
        | syn::Stmt::Item(_)
        | syn::Stmt::Macro(_) => {}
    }
}

fn traverse_expr(expr: &mut syn::Expr) {
    match expr {
        syn::Expr::Array(expr_array) => expr_array.elems.iter_mut().for_each(traverse_expr),
        syn::Expr::Assign(expr_assign) => {
            traverse_expr(&mut expr_assign.left);
            traverse_expr(&mut expr_assign.right);
        }
        syn::Expr::Async(expr_async) => traverse_block(&mut expr_async.block),
        syn::Expr::Await(expr_await) => traverse_expr(&mut expr_await.base),
        syn::Expr::Binary(expr_binary) => {
            traverse_expr(&mut expr_binary.left);
            traverse_expr(&mut expr_binary.right);

            if let Some(op) = CheckedOp::from_bin_op(expr_binary.op) {
                replace_with_checked(expr, op);
            }
        }
        syn::Expr::Block(expr_block) => traverse_block(&mut expr_block.block),
        syn::Expr::Break(expr_break) => {
            if let Some(expr) = &mut expr_break.expr {
                traverse_expr(expr);
            }
        }
        syn::Expr::Call(expr_call) => {
            traverse_expr(&mut expr_call.func);
            expr_call.args.iter_mut().for_each(traverse_expr);
        }
        syn::Expr::Cast(expr_cast) => traverse_expr(&mut expr_cast.expr),
        syn::Expr::Closure(expr_closure) => traverse_expr(&mut expr_closure.body),
        syn::Expr::Const(_) => {} // const not supported by safe math
        syn::Expr::Continue(_) => {}
        syn::Expr::Field(expr_field) => traverse_expr(&mut expr_field.base),
        syn::Expr::ForLoop(expr_for_loop) => traverse_expr(&mut expr_for_loop.expr),
        syn::Expr::Group(expr_group) => traverse_expr(&mut expr_group.expr),
        syn::Expr::If(expr_if) => {
            traverse_expr(&mut expr_if.cond);
            traverse_block(&mut expr_if.then_branch);
            if let Some((_, else_branch)) = &mut expr_if.else_branch {
                traverse_expr(else_branch);
            }
        }
        syn::Expr::Index(expr_index) => {
            traverse_expr(&mut expr_index.expr);
            traverse_expr(&mut expr_index.index);
        }
        syn::Expr::Infer(_) => {}
        syn::Expr::Let(expr_let) => traverse_expr(&mut expr_let.expr),
        syn::Expr::Lit(_) => {}
        syn::Expr::Loop(expr_loop) => {
            traverse_block(&mut expr_loop.body);
        }
        syn::Expr::Macro(_) => {}
        syn::Expr::Match(expr_match) => {
            traverse_expr(&mut expr_match.expr);
            expr_match.arms.iter_mut().for_each(|arm| {
                if let Some((_, guard)) = &mut arm.guard {
                    traverse_expr(guard);
                }
                traverse_expr(&mut arm.body);
            });
        }
        syn::Expr::MethodCall(expr_method_call) => {
            traverse_expr(&mut expr_method_call.receiver);
            expr_method_call.args.iter_mut().for_each(traverse_expr);
        }
        syn::Expr::Paren(expr_paren) => traverse_expr(&mut expr_paren.expr),
        syn::Expr::Path(_) => {}
        syn::Expr::Range(expr_range) => {
            if let Some(start) = &mut expr_range.start {
                traverse_expr(start);
            }
            if let Some(end) = &mut expr_range.end {
                traverse_expr(end);
            }
        }
        syn::Expr::RawAddr(expr_raw_addr) => traverse_expr(&mut expr_raw_addr.expr),
        syn::Expr::Reference(expr_reference) => traverse_expr(&mut expr_reference.expr),
        syn::Expr::Repeat(expr_repeat) => {
            traverse_expr(&mut expr_repeat.expr);
            traverse_expr(&mut expr_repeat.len);
        }
        syn::Expr::Return(expr_return) => {
            if let Some(expr) = &mut expr_return.expr {
                traverse_expr(expr);
            }
        }
        syn::Expr::Struct(expr_struct) => {
            expr_struct
                .fields
                .iter_mut()
                .for_each(|field| traverse_expr(&mut field.expr));
            if let Some(rest) = &mut expr_struct.rest {
                traverse_expr(rest);
            }
        }
        syn::Expr::Try(expr_try) => traverse_expr(&mut expr_try.expr),
        syn::Expr::TryBlock(expr_try_block) => traverse_block(&mut expr_try_block.block),
        syn::Expr::Tuple(expr_tuple) => {
            expr_tuple.elems.iter_mut().for_each(traverse_expr);
        }
        syn::Expr::Unary(expr_unary) => traverse_expr(&mut expr_unary.expr),
        syn::Expr::Unsafe(expr_unsafe) => traverse_block(&mut expr_unsafe.block),
        syn::Expr::Verbatim(_) => {}
        syn::Expr::While(expr_while) => {
            traverse_expr(&mut expr_while.cond);
            traverse_block(&mut expr_while.body);
        }
        syn::Expr::Yield(expr_yield) => {
            if let Some(expr) = &mut expr_yield.expr {
                traverse_expr(expr)
            }
        }
        _ => unimplemented!(),
    }
}

fn build_use_item() -> syn::ItemUse {
    syn::ItemUse {
        // #[allow(unused)]
        attrs: vec![syn::Attribute {
            pound_token: Default::default(),
            style: syn::AttrStyle::Outer,
            bracket_token: Default::default(),
            meta: syn::Meta::List(syn::MetaList {
                path: build_simple_path(false, &["allow"]),
                delimiter: syn::MacroDelimiter::Brace(Default::default()),
                tokens: quote! { unused },
            }),
        }],
        // use ::safe_math::num_traits::{ ... };
        vis: syn::Visibility::Inherited,
        use_token: Default::default(),
        leading_colon: Some(Default::default()),
        tree: syn::UseTree::Path(syn::UsePath {
            ident: syn::Ident::new("safe_math", Span::call_site()),
            colon2_token: Default::default(),
            tree: Box::new(syn::UseTree::Path(syn::UsePath {
                ident: syn::Ident::new("num_traits", Span::call_site()),
                colon2_token: Default::default(),
                tree: Box::new(syn::UseTree::Group(syn::UseGroup {
                    brace_token: Default::default(),
                    items: Punctuated::from_iter(
                        ["CheckedAdd", "CheckedSub", "CheckedMul", "CheckedDiv"]
                            .iter()
                            .map(|trait_name| {
                                syn::UseTree::Name(syn::UseName {
                                    ident: syn::Ident::new(trait_name, Span::call_site()),
                                })
                            }),
                    ),
                })),
            })),
        }),
        semi_token: Default::default(),
    }
}

/// # Panics
/// Panics if expr variant is not Binary
fn replace_with_checked(expr: &mut syn::Expr, op: CheckedOp) {
    replace_with_or_abort(expr, |expr| {
        let repr = expr.to_token_stream();

        let syn::Expr::Binary(binary_expr) = expr else {
            unreachable!()
        };

        let receiver = Box::new(syn::Expr::MethodCall(syn::ExprMethodCall {
            attrs: binary_expr.attrs,
            receiver: binary_expr.left,
            dot_token: Default::default(),
            method: syn::Ident::new(op.method_name(), Span::call_site()),
            turbofish: None,
            paren_token: Default::default(),
            args: Punctuated::from_iter([syn::Expr::Reference(syn::ExprReference {
                attrs: vec![],
                and_token: Default::default(),
                mutability: None,
                expr: binary_expr.right,
            })]),
        }));

        let expr = Box::new(syn::Expr::MethodCall(wrap_ok_or(receiver, op, repr)));

        syn::Expr::Try(syn::ExprTry {
            attrs: vec![],
            expr,
            question_token: Default::default(),
        })
    });
}

fn wrap_ok_or(receiver: Box<syn::Expr>, op: CheckedOp, repr: TokenStream) -> syn::ExprMethodCall {
    let mut fields = Punctuated::from_iter([
        syn::FieldValue {
            attrs: vec![],
            member: syn::Member::Named(syn::Ident::new("op", Span::call_site())),
            colon_token: Some(Default::default()),
            expr: syn::Expr::Path(syn::ExprPath {
                attrs: vec![],
                qself: None,
                path: build_simple_path(true, &["safe_math", "CheckedOp", op.name()]),
            }),
        },
        syn::FieldValue {
            attrs: vec![],
            member: syn::Member::Named(syn::Ident::new("repr", Span::call_site())),
            colon_token: Some(Default::default()),
            expr: syn::Expr::Macro(syn::ExprMacro {
                attrs: vec![],
                mac: syn::Macro {
                    path: build_simple_path(false, &["stringify"]),
                    bang_token: Default::default(),
                    delimiter: syn::MacroDelimiter::Paren(Default::default()),
                    tokens: repr,
                },
            }),
        },
    ]);

    for name in ["file", "line", "column"] {
        let ident = syn::Ident::new(name, Span::call_site());
        let field_value = build_field_value_macro(ident);
        fields.push(field_value);
    }

    syn::ExprMethodCall {
        attrs: vec![],
        receiver,
        dot_token: Default::default(),
        method: syn::Ident::new("ok_or", Span::call_site()),
        turbofish: None,
        paren_token: Default::default(),
        args: Punctuated::from_iter([syn::Expr::Struct(syn::ExprStruct {
            attrs: vec![],
            qself: None,
            path: build_simple_path(true, &["safe_math", "SafeMathError"]),
            brace_token: Default::default(),
            fields,
            dot2_token: None,
            rest: None,
        })]),
    }
}

/// Builds field value like file: file!() or line: line!()
fn build_field_value_macro(ident: syn::Ident) -> syn::FieldValue {
    syn::FieldValue {
        attrs: vec![],
        member: syn::Member::Named(ident.clone()),
        colon_token: Some(Default::default()),
        expr: syn::Expr::Macro(syn::ExprMacro {
            attrs: vec![],
            mac: syn::Macro {
                path: syn::Path {
                    leading_colon: None,
                    segments: Punctuated::from_iter([syn::PathSegment {
                        ident,
                        arguments: syn::PathArguments::None,
                    }]),
                },
                bang_token: Default::default(),
                delimiter: syn::MacroDelimiter::Paren(Default::default()),
                tokens: TokenStream::new(),
            },
        }),
    }
}

fn build_simple_path(leading_colon: bool, strings: &[&str]) -> syn::Path {
    syn::Path {
        leading_colon: leading_colon.then(Default::default),
        segments: Punctuated::from_iter(strings.iter().map(|string| syn::PathSegment {
            ident: syn::Ident::new(string, Span::call_site()),
            arguments: syn::PathArguments::None,
        })),
    }
}

#[cfg(test)]
mod test {

    use crate::{CheckedOp, replace_with_checked};

    #[test]
    fn test_replace_with_checked() {
        const INPUT: &str = "a + b";
        const EXPECTED: &str = r#"
            a
            .checked_add(&b)
            .ok_or(::safe_math::SafeMathError {
                op: ::safe_math::CheckedOp::CheckedAdd,
                repr: stringify!(a + b),
                file: file!(),
                line: line!(),
                column: column!()
            })?
        "#;

        let mut input: syn::Expr = syn::parse_str(INPUT).unwrap();
        let expected: syn::Expr = syn::parse_str(EXPECTED).unwrap();

        replace_with_checked(&mut input, CheckedOp::CheckedAdd);
        assert_eq!(input, expected);
    }
}
