extern crate proc_macro;
use proc_macro::TokenStream;
use quote::{format_ident, quote};

/// Derive macro for IntoStr trait
/// This macro generates an implementation of the IntoStr trait for enums.
/// It uses the variant names and optional labels to create the implementation.
///
/// Example:
/// ```
/// #[derive(IntoStr)]
/// #[into_str_ncc=4]
/// enum MyEnum {
///     #[into_str_label = "another"]
///     Variant1,
///     Variant2,
/// }
/// ```
/// Will generate the following implementation:
/// ```
/// impl MyEnum {
///     fn into_str(&self) -> &str {
///         match self {
///             MyEnum::Variant1 => "another",
///             MyEnum::Variant2 => "Variant2",
///         }
///     }
///     fn from_str(s: &str) -> Option<Self> {
///         match s {
///             "another" => Some(MyEnum::Variant1),
///             "Variant2" => Some(MyEnum::Variant2),
///             _ => None,
///         }
///     }
///     fn from_str_ignore_case(s: &str) -> Option<Self> {
///         match s.to_lowercase().as_str() {
///             "another" => Some(MyEnum::Variant1),
///             "variant2" => Some(MyEnum::Variant2),
///             _ => None,
///         }
///     }
///     pub fn from_4cc(s: &[u8; 4]) -> Option<Self> {
///         match s {
///             b"anot" => Some(MyEnum::Variant1),
///             b"vari" => Some(MyEnum::Variant2),
///             _ => None,
///         }
///     }
/// ```
#[proc_macro_derive(IntoStr, attributes(into_str_label, into_str_ncc))]
pub fn into_str_derive(input: TokenStream) -> TokenStream {
    let ast = syn::parse_macro_input!(input as syn::DeriveInput);
    let ncc: Option<usize> = ast.attrs.iter().find_map(|attr| {
        if attr.path().is_ident("into_str_ncc") {
            let meta = &attr.meta;
            if let syn::Meta::NameValue(nv) = meta {
                if let syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Int(lit_int),
                    ..
                }) = &nv.value
                {
                    return lit_int.base10_parse::<usize>().ok();
                }
            }
        }
        None
    });
    // Check if it is enum
    if let syn::Data::Enum(ref data_enum) = ast.data {
        let enum_name = &ast.ident;
        // Match arms for into_str, from_str, and from_str_ignore_case
        let mut into_str_arms = Vec::new();
        let mut from_str_arms = Vec::new();
        let mut from_str_ignore_case_arms = Vec::new();
        let mut from_ncc_arms = Vec::new();
        for variant in &data_enum.variants {
            let variant_name = &variant.ident;
            let mut variant_fields_lval = Vec::new();
            let mut variant_fields_rval = Vec::new();
            let (variant_name_lvalue, variant_name_rvalue) = match &variant.fields {
                syn::Fields::Unnamed(fields) => {
                    for _ in fields.unnamed.iter() {
                        variant_fields_lval.push(quote! { _ });
                        variant_fields_rval.push(quote! { Default::default() });
                    }
                    (
                        quote! {#variant_name (#(#variant_fields_lval),*)},
                        quote! {#variant_name (#(#variant_fields_rval),*)},
                    )
                }
                syn::Fields::Named(fields) => {
                    for field in fields.named.iter() {
                        let field_ident = &field.ident;
                        variant_fields_lval.push(quote! { #field_ident : _ });
                        variant_fields_rval.push(quote! { #field_ident : Default::default() });
                    }
                    (
                        quote! {#variant_name {#(#variant_fields_lval),*}},
                        quote! {#variant_name {#(#variant_fields_rval),*}},
                    )
                }
                syn::Fields::Unit => (quote! {#variant_name}, quote! {#variant_name}),
            };
            // Get the label for the variant
            let label = variant
                .attrs
                .iter()
                .find_map(|attr| {
                    if attr.path().is_ident("into_str_label") {
                        let meta = &attr.meta;
                        if let syn::Meta::NameValue(nv) = meta {
                            if let syn::Expr::Lit(syn::ExprLit {
                                lit: syn::Lit::Str(lit_str),
                                ..
                            }) = &nv.value
                            {
                                return Some(lit_str.value());
                            }
                        }
                    }
                    None
                })
                .unwrap_or_else(|| variant_name.to_string());
            let label_lower = label.to_lowercase();
            // If ncc is specified, generate ncc match arms
            if let Some(ncc) = ncc {
                let longer_label_lower = label_lower.clone() + " ".repeat(ncc).as_str();
                let ncc_bytes = &longer_label_lower.as_bytes()[..ncc];
                if ncc == 2 {
                    let ncc_bytes: [u8; 2] = ncc_bytes.try_into().unwrap();
                    let ncc_16 = u16::from_be_bytes(ncc_bytes);
                    from_ncc_arms.push(quote! {
                        #ncc_16 => Some(#enum_name::#variant_name_rvalue),
                    });
                } else if ncc == 4 {
                    let ncc_bytes: [u8; 4] = ncc_bytes.try_into().unwrap();
                    let ncc_32 = u32::from_be_bytes(ncc_bytes);
                    from_ncc_arms.push(quote! {
                        #ncc_32 => Some(#enum_name::#variant_name_rvalue),
                    });
                } else if ncc == 8 {
                    let ncc_bytes: [u8; 8] = ncc_bytes.try_into().unwrap();
                    let ncc_64 = u64::from_be_bytes(ncc_bytes);
                    from_ncc_arms.push(quote! {
                        #ncc_64 => Some(#enum_name::#variant_name_rvalue),
                    });
                } else if ncc == 16 {
                    let ncc_bytes: [u8; 16] = ncc_bytes.try_into().unwrap();
                    let ncc_128 = u128::from_be_bytes(ncc_bytes);
                    from_ncc_arms.push(quote! {
                        #ncc_128 => Some(#enum_name::#variant_name_rvalue),
                    });
                } else {
                    from_ncc_arms.push(quote! {
                        [#(#ncc_bytes),*] => Some(#enum_name::#variant_name_rvalue),
                    });
                }
            }
            // Match arms for into_str
            into_str_arms.push(quote! {
                #enum_name::#variant_name_lvalue => #label,
            });
            // Match arms for from_str
            from_str_arms.push(quote! {
                #label => Some(#enum_name::#variant_name_rvalue),
            });
            // Match arms for from_str_ignore_case
            from_str_ignore_case_arms.push(quote! {
                #label_lower => Some(#enum_name::#variant_name_rvalue),
            });
        }
        let ncc_fn_name = format_ident!("from_{}cc", ncc.unwrap_or(0));
        let ncc_fn = if let Some(ncc) = ncc {
            let ncc_type = match ncc {
                2 => quote! { u16::from_be_bytes },
                4 => quote! { u32::from_be_bytes },
                8 => quote! { u64::from_be_bytes },
                16 => quote! { u128::from_be_bytes },
                _ => quote! {},
            };
            quote! { pub fn #ncc_fn_name(s: &[u8; #ncc]) -> Option<Self> {
                let s = #ncc_type (*s);
                match s {
                    #(#from_ncc_arms)*
                    _ => None,
                }
            }}
        } else {
            quote! {}
        };
        let gen = quote! {
            impl #enum_name {
                pub fn into_str(&self) -> &str {
                    match self {
                        #(#into_str_arms)*
                    }
                }
                pub fn from_str(s: &str) -> Option<Self> {
                    match s {
                        #(#from_str_arms)*
                        _ => None,
                    }
                }
                pub fn from_str_ignore_case(s: &str) -> Option<Self> {
                    match s.to_lowercase().as_str() {
                        #(#from_str_ignore_case_arms)*
                        _ => None,
                    }
                }
                #ncc_fn
            }
        };
        gen.into()
    } else {
        panic!("IntoStr can only be derived for enums");
    }
}
