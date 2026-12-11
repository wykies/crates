#[macro_export]
macro_rules! uuid_wrapper {
    ($name: ident $(, $v:vis)?) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        $($v)? struct $name(uuid::Uuid);

        #[allow(clippy::allow_attributes, reason = "cannot use expect as it is sometimes used")]
        #[allow(dead_code, reason = "may not always be used by all callers")]
        impl $name {
            pub(crate) fn as_uuid(&self) -> &uuid::Uuid{
                &self.0
            }
        }

        impl From<uuid::Uuid> for $name {
            fn from(value: uuid::Uuid) -> Self {
                Self(value)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }

        impl From<&$name> for egui::WidgetText {
            fn from(value: &$name) -> Self {
                value.to_string().into()
            }
        }

    };
}

#[cfg(test)]
mod tests {

    #[test]
    fn ensure_macro_compiles() {
        uuid_wrapper!(TestUuidPrivate);
        uuid_wrapper!(TestUuidPub, pub);
        uuid_wrapper!(TestUuidPubCrate, pub(crate));
    }
}
