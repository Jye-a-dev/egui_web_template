use validator::Validate;

use crate::features::example::types::{ExampleCategory, NewExampleDraft};

#[derive(Debug, Clone, Validate)]
pub struct ExampleInputSchema {
    #[validate(length(min = 3, max = 80, message = "Tiêu đề phải có từ 3 đến 80 ký tự."))]
    pub title: String,

    #[validate(length(max = 180, message = "Ghi chú tối đa 180 ký tự."))]
    pub note: String,

    pub category: ExampleCategory,
}

pub fn validate_draft(draft: &NewExampleDraft) -> Result<ExampleInputSchema, Vec<String>> {
    let schema = ExampleInputSchema {
        title: draft.title.trim().to_owned(),
        note: draft.note.trim().to_owned(),
        category: draft.category.unwrap_or(ExampleCategory::Ui),
    };

    match schema.validate() {
        Ok(()) => Ok(schema),
        Err(errors) => {
            let messages = errors
                .field_errors()
                .values()
                .flat_map(|field_errs| field_errs.iter())
                .filter_map(|err| err.message.as_ref().map(|m| m.to_string()))
                .collect();
            Err(messages)
        }
    }
}
