use crate::helpers::{assert_faults, assert_meaning, last, names, of_cafe24, of_naver, part};

#[test]
fn the_products_of_both_providers_in_one_file() {
    let paths = "fn a(product: cafe24::Product) -> Text { product.code }\n\
        fn b(product: naver::Product) -> Text { product.code }";
    let names = names(&[("paths.pleand", paths)]);
    for (path, meaning) in [
        ("cafe24::Product", of_cafe24("Product")),
        ("naver::Product", of_naver("Product")),
    ] {
        assert_meaning(&names, ("paths.pleand", part(paths, path)), &meaning);
    }

    let uses = "use cafe24::Product\nuse naver::Product";
    assert_faults(
        &[("paths.pleand", paths), ("uses.pleand", uses)],
        &[(
            "uses.pleand",
            Some(last(uses, "Product")),
            "the file gives `Product` on line 1 already",
        )],
    );
}
