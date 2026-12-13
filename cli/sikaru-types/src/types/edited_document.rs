pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EditedDocument {
    #[serde(default)]
    pub document: String,
    #[serde(default)]
    pub files: HashMap<String, String>,
    /// A related setting was updated by this edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
    #[serde(default)]
    pub validation: DocumentValidationView,
}

impl EditedDocument {
    pub fn builder() -> EditedDocumentBuilder {
        <EditedDocumentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EditedDocumentBuilder {
    document: Option<String>,
    files: Option<HashMap<String, String>>,
    notice: Option<String>,
    validation: Option<DocumentValidationView>,
}

impl EditedDocumentBuilder {
    pub fn document(mut self, value: impl Into<String>) -> Self {
        self.document = Some(value.into());
        self
    }

    pub fn files(mut self, value: HashMap<String, String>) -> Self {
        self.files = Some(value);
        self
    }

    pub fn notice(mut self, value: impl Into<String>) -> Self {
        self.notice = Some(value.into());
        self
    }

    pub fn validation(mut self, value: DocumentValidationView) -> Self {
        self.validation = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EditedDocument`].
    /// This method will fail if any of the following fields are not set:
    /// - [`document`](EditedDocumentBuilder::document)
    /// - [`files`](EditedDocumentBuilder::files)
    /// - [`validation`](EditedDocumentBuilder::validation)
    pub fn build(self) -> Result<EditedDocument, BuildError> {
        Ok(EditedDocument {
            document: self.document.ok_or_else(|| BuildError::missing_field("document"))?,
            files: self.files.ok_or_else(|| BuildError::missing_field("files"))?,
            notice: self.notice,
            validation: self.validation.ok_or_else(|| BuildError::missing_field("validation"))?,
        })
    }
}
