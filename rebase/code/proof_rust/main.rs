//! Read Rust on stdin and print the tokens of one uniquely named function.
use proc_macro2::{TokenStream, TokenTree::*};
use quote::ToTokens;
use syn::visit::{self, Visit};

struct Find(String, Vec<TokenStream>);
impl<'a> Visit<'a> for Find {
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        if f.sig.ident == self.0 { self.1.push(f.to_token_stream()); }
        visit::visit_item_fn(self, f);
    }
    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
        if f.sig.ident == self.0 { self.1.push(f.to_token_stream()); }
        visit::visit_impl_item_fn(self, f);
    }
}

// Rust represents documentation comments as #[doc = "..."].
fn tokens(s: TokenStream) {
    let v: Vec<_> = s.into_iter().collect();
    let mut i = 0;
    while i < v.len() {
        if matches!(&v[i], Punct(p) if p.as_char() == '#') {
            let j = i + 1 + usize::from(matches!(v.get(i+1), Some(Punct(p)) if p.as_char() == '!'));
            if let Some(Group(g)) = v.get(j) {
                if g.delimiter() == proc_macro2::Delimiter::Bracket && g.stream().to_string().starts_with("doc = ") {
                    i = j + 1;
                    continue;
                }
            }
        }
        match &v[i] {
            Group(g) => { print!("{:?}(", g.delimiter()); tokens(g.stream()); print!(")"); }
            Punct(p) => print!("{}{:?}", p.as_char(), p.spacing()),
            t => print!("{}:{}", t.to_string().len(), t),
        }
        i += 1;
    }
}

fn main() -> Result<(), String> {
    let mut f = Find(std::env::args().nth(1).ok_or("supply a function name")?, vec![]);
    let src = std::io::read_to_string(std::io::stdin()).map_err(|e| e.to_string())?;
    f.visit_file(&syn::parse_file(&src).map_err(|e| format!("fix Rust source: {e}"))?);
    if f.1.len() != 1 { return Err(format!("expected one fn {}, found {}", f.0, f.1.len())); }
    tokens(f.1.pop().unwrap());
    Ok(())
}
