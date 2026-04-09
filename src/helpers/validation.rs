use serde::Serialize;
use std::collections::HashMap;
use validator::ValidationErrors;

#[derive(Serialize)]
pub struct ValidationErrorResponse {
    errors: HashMap<String, String>,
}

pub fn format_validation_errors(errors: ValidationErrors) -> ValidationErrorResponse {
    let mut error_map = HashMap::new();

    for (field, field_errors) in errors.field_errors() {
        if let Some(error) = field_errors.first() {
            if let Some(message) = &error.message {
                error_map.insert(field.to_string(), message.to_string());
            } else {
                error_map.insert(field.to_string(), error.code.to_string());
            }
        }
    }

    ValidationErrorResponse { errors: error_map }
}
