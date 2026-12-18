use pleand_names::Provider;

const CAFE24: &str = "cafe24";

const TYPES_OF_CAFE24: [&str; 3] = ["Shop", "Category", "Product"];

pub fn providers() -> Vec<Provider> {
    vec![Provider {
        name: CAFE24.to_owned(),
        types: TYPES_OF_CAFE24.map(str::to_owned).to_vec(),
    }]
}
