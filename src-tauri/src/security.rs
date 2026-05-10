#[allow(dead_code)]
pub fn mask_secret(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }

    "******".to_string()
}
