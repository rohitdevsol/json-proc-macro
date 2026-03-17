use core::panic;
use proc_macro::TokenStream;
use quote::quote;
use syn::{ Data, DeriveInput, Fields, parse };

#[proc_macro_derive(ToJson)]
pub fn to_json_serive(input: TokenStream) -> TokenStream {
    let ast: DeriveInput = parse(input).unwrap();
    let name = &ast.ident;

    let pairs = match &ast.data {
        Data::Struct(data_struct) => {
            match &data_struct.fields {
                Fields::Named(fields) => {
                    let field_names: Vec<_> = fields.named
                        .iter()
                        .map(|f| f.ident.as_ref().unwrap())
                        .collect();

                    let names: Vec<_> = field_names
                        .iter()
                        .map(|ident| {
                            let key = ident.to_string();
                            quote! {
                                format!("\"{}\":{}", #key, self.#ident)
                            }
                        })
                        .collect();
                    names
                }
                _ => panic!("Only the named fields are allowed"),
            }
        }
        _ => panic!("Only allowed on the structs"),
    };

    let expanded =
        quote! {
        impl ToJson for #name {
            fn to_json(&self) -> String {
                let body = vec![#(#pairs),*].join(",");
                format!("{{{}}}", body)
            }
        }
    };
    TokenStream::from(expanded)
}
