use pleand_types::{Field, Kind, Presence, Provider, TypeOfAField, TypeOfAProvider};

const CAFE24: &str = "cafe24";
const SHOP: &str = "Shop";
const CATEGORY: &str = "Category";
const NAVER: &str = "naver";
const STORE: &str = "Store";
const PRODUCT: &str = "Product";

fn required(name: &str, ty: TypeOfAField) -> Field {
    Field {
        name: name.to_owned(),
        ty,
        presence: Presence::Required,
    }
}

fn optional(name: &str, ty: TypeOfAField) -> Field {
    Field {
        presence: Presence::Optional,
        ..required(name, ty)
    }
}

fn assigned(name: &str, ty: TypeOfAField) -> Field {
    Field {
        presence: Presence::Assigned,
        ..required(name, ty)
    }
}

fn types_of_cafe24() -> Vec<TypeOfAProvider> {
    vec![
        TypeOfAProvider {
            name: SHOP.to_owned(),
            kind: Kind::Target,
            fields: vec![
                required("mall", TypeOfAField::Text),
                required("app", TypeOfAField::Secret),
            ],
        },
        TypeOfAProvider {
            name: CATEGORY.to_owned(),
            kind: Kind::Thing,
            fields: vec![
                required("name", TypeOfAField::Text),
                assigned("number", TypeOfAField::Int),
            ],
        },
        TypeOfAProvider {
            name: PRODUCT.to_owned(),
            kind: Kind::Thing,
            fields: vec![
                required("code", TypeOfAField::Text),
                required("name", TypeOfAField::Text),
                required("price", TypeOfAField::Int),
                optional("category", TypeOfAField::OfTheProvider(CATEGORY.to_owned())),
                optional("stock", TypeOfAField::Int),
                optional("display", TypeOfAField::Bool),
                optional("selling", TypeOfAField::Bool),
                assigned("number", TypeOfAField::Int),
            ],
        },
    ]
}

fn types_of_naver() -> Vec<TypeOfAProvider> {
    vec![
        TypeOfAProvider {
            name: STORE.to_owned(),
            kind: Kind::Target,
            fields: vec![
                required("account", TypeOfAField::Text),
                required("app", TypeOfAField::Secret),
            ],
        },
        TypeOfAProvider {
            name: PRODUCT.to_owned(),
            kind: Kind::Thing,
            fields: vec![
                required("code", TypeOfAField::Text),
                required("name", TypeOfAField::Text),
                required("price", TypeOfAField::Int),
                optional("stock", TypeOfAField::Int),
                optional("selling", TypeOfAField::Bool),
                assigned("number", TypeOfAField::Int),
            ],
        },
    ]
}

pub fn providers() -> Vec<Provider> {
    vec![
        Provider {
            name: CAFE24.to_owned(),
            types: types_of_cafe24(),
        },
        Provider {
            name: NAVER.to_owned(),
            types: types_of_naver(),
        },
    ]
}

pub fn names_of_the_types(providers: &[Provider]) -> Vec<pleand_names::Provider> {
    providers
        .iter()
        .map(|provider| pleand_names::Provider {
            name: provider.name.clone(),
            types: provider.types.iter().map(|ty| ty.name.clone()).collect(),
        })
        .collect()
}
