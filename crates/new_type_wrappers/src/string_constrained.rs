#[macro_export]
macro_rules! string_constrained_wrapper {
    ($name: ident, $max_length: expr, $always_case: expr) => {
        #[derive(
            Debug, serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, PartialOrd, Ord,
        )]
        pub(crate) struct $name(String);

        impl TryFrom<String> for $name {
            type Error = $crate::ConversionError;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                if value.is_empty() {
                    return Err($crate::ConversionError::Empty{type_name: stringify!($name)});
                }
                if value.len() > Self::MAX_LENGTH {
                    return Err($crate::ConversionError::MaxExceeded {
                        max: Self::MAX_LENGTH,
                        actual: value.len(),
                        type_name: stringify!($name),
                    });
                }
                let value = match $always_case {
                    AlwaysCase::Any => value,
                    AlwaysCase::Lower => value.to_lowercase(),
                    AlwaysCase::Upper => value.to_uppercase(),
                };

                Ok(Self(value))
            }
        }

        impl TryFrom<&str> for $name {
            type Error = $crate::ConversionError;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                value.to_string().try_into()
            }
        }


        impl $name {
            pub const MAX_LENGTH: usize = $max_length;

            #[allow(clippy::allow_attributes, reason = "cannot use expect as it is sometimes used")]
            #[allow(unused, reason = "may not always be used by all callers")]
            pub fn try_from_opt(value: Option<String>) -> Result<Option<Self>, $crate::ConversionError> {
                match value {
                    Some(value) if value.is_empty() => Ok(None),
                    Some(value) => Ok(Some(value.try_into()?)),
                    None => Ok(None),
                }
            }

            #[allow(clippy::allow_attributes, reason = "cannot use expect as it is sometimes used")]
            #[allow(unused, reason = "may not always be used by all callers")]
            pub fn as_str(&self) -> &str {
                self.0.as_str()
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<&$name> for egui::WidgetText {
            fn from(value: &$name) -> Self {
                (&value.0).into()
            }
        }

        impl From<&$name> for egui::RichText {
            fn from(value: &$name) -> Self {
                value.to_string().into()
            }
        }

        impl std::ops::Deref for $name {
            type Target = str;

            fn deref(&self) -> &Self::Target {
                &self.0[..]
            }
        }

        #[cfg(feature = "server_only")]
        impl sqlx::Encode<'_, Db> for $name {
            fn encode_by_ref(
                &self,
                buf: &mut <Db as sqlx::Database>::ArgumentBuffer,
            ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
                <String as sqlx::Encode<'_, Db>>::encode_by_ref(&self.0, buf)
            }
        }

        #[cfg(feature = "server_only")]
        impl sqlx::Type<Db> for $name {
            fn type_info() -> <Db as sqlx::Database>::TypeInfo {
                <String as sqlx::Type<Db>>::type_info()
            }
        }
    };
}

pub enum AlwaysCase {
    Any,
    Lower,
    Upper,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_macro_compiles() {
        string_constrained_wrapper!(TestStrType, 10, AlwaysCase::Any);
    }
}
