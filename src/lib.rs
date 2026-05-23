extern crate proc_macro;
use std::collections::HashMap;

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Expr, ExprPath, parse_quote, parse_str, parse2, visit_mut::VisitMut};

#[derive(Default)]
struct MoveVisitor {
    dict: HashMap<String, Expr>,
}

impl VisitMut for MoveVisitor {
    fn visit_expr_mut(&mut self, node: &mut syn::Expr) {
        if let Expr::Macro(func) = node {
            let func_body: Expr = func.mac.parse_body().unwrap();
            let func_path = &func.mac.path;
            if func_path.segments.len() == 1 {
                if let Some(func_name) = func_path.segments.first() {
                    if func_name.ident == "take" {
                        let alias = format!("_shared{}", self.dict.len());
                        let ident: ExprPath = parse_str(&alias).unwrap();
                        let body = parse_quote!(let #ident = #func_body);
                        self.dict.insert(alias, parse2(body).unwrap());
                        *node = Expr::Path(ident);
                    }
                }
            }
        }
        // Recursively visit child expressions
        syn::visit_mut::visit_expr_mut(self, node);
    }
}

#[proc_macro]
pub fn share(input: TokenStream) -> TokenStream {
    internal(input.into()).into()
}

fn internal(input: TokenStream2) -> TokenStream2 {
    let mut expr: Expr = parse2(input).unwrap();
    let mut visitor = MoveVisitor::default();
    visitor.visit_expr_mut(&mut expr);
    let bodies = visitor.dict.values();

    match &expr {
        Expr::Async(async_expr)=>{
            let body = &async_expr.block;
            quote! {{#( #bodies );*; async move #body}}
        },
        Expr::Closure(closure)=>{
            if closure.asyncness.is_some(){
                let body = &closure.body;
                let inputs = &closure.inputs;
                quote! {{#( #bodies );*; async move |#inputs| #body}}
            }else{
                quote! {{#( #bodies );*; move #expr}}    
            }
        },
        _=>{
            quote! {{#( #bodies );*; move #expr}}
        }
    }
    
}

#[test]
fn test_visitor() {
    use quote::ToTokens;
    let input_tokens = quote! {|x| { x * take!(s.clone()) }};

    let mut input: Expr = parse2(input_tokens).unwrap();

    let mut visitor = MoveVisitor::default();
    visitor.visit_expr_mut(&mut input);

    let expected_code = quote! {|x| {x * _shared0}};
    assert_eq!(
        input.to_token_stream().to_string(),
        expected_code.to_string()
    );
}

#[test]
fn test_closure_syntax() {
    let input_tokens = quote! {|x| { x * take!(s.clone()) }};

    let output = internal(input_tokens.into());

    let expected_code = quote! {{ let _shared0 = s.clone(); move |x| {x * _shared0}}};
    assert_eq!(output.to_string(), expected_code.to_string());
}


#[test]
fn test_async_syntax() {
    let input_tokens = quote! {async { x * take!(s.clone()) }};

    let output = internal(input_tokens.into());

    let expected_code = quote! {{ let _shared0 = s.clone(); async move {x * _shared0}}};
    assert_eq!(output.to_string(), expected_code.to_string());
}




#[test]
fn test_async_closure_syntax() {
    let input_tokens = quote! {async |x| { x * take!(s.clone()) }};

    let output = internal(input_tokens.into());

    let expected_code = quote! {{ let _shared0 = s.clone(); async move |x| {x * _shared0}}};
    assert_eq!(output.to_string(), expected_code.to_string());
}