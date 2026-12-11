#[macro_export]
macro_rules! char_array_wrapper {
    ($name: ident, $length: expr, $always_case: expr $(, $v:vis)?) => {
        #[derive(
            Debug, serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Copy
        )]
        $($v)? struct $name([char; Self::LENGTH]);

        #[allow(clippy::allow_attributes, reason = "cannot use expect as it is sometimes used")]
        #[allow(dead_code, reason = "may not always be used by all callers")]
        impl $name {
            pub const LENGTH: usize = $length;

            pub fn try_from_opt(value: Option<String>) -> Result<Option<Self>, $crate::ConversionError> {
                match value {
                    Some(value) if value.is_empty() => Ok(None),
                    Some(value) => Ok(Some(value.try_into()?)),
                    None => Ok(None),
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let mut result = String::new();
                for ch in self.0.iter().cloned().filter(|&c| c != ' ') {
                    result.push(ch);
                }

                write!(f, "{result}")
            }
        }

        impl TryFrom<String> for $name {
            type Error = $crate::ConversionError;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                if value.is_empty() {
                    return Err($crate::ConversionError::Empty {
                        type_name: stringify!($name),
                    });
                }
                if value.len() > Self::LENGTH {
                    return Err($crate::ConversionError::MaxExceeded {
                        max: Self::LENGTH,
                        actual: value.len(),
                        type_name: stringify!($name),
                    });
                }
                let value = match $always_case {
                    AlwaysCase::Any => value,
                    AlwaysCase::Lower => value.to_lowercase(),
                    AlwaysCase::Upper => value.to_uppercase(),
                };

                let mut char_array = [' '; Self::LENGTH];
                for (i, c) in value.char_indices() {
                    assert!(
                        i <= Self::LENGTH,
                        "input was not properly validated, max length exceeded"
                    );
                    char_array[i] = c;
                }
                Ok(Self(char_array))
            }
        }

        impl TryFrom<&str> for $name {
            type Error = $crate::ConversionError;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                value.to_string().try_into()
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.to_string()
            }
        }

        impl From<&$name> for egui::WidgetText {
            fn from(value: &$name) -> Self {
                value.to_string().into()
            }
        }

        impl From<&$name> for egui::RichText {
            fn from(value: &$name) -> Self {
                value.to_string().into()
            }
        }

        #[cfg(feature = "server_only")]
        impl sqlx::Encode<'_, Db> for $name {
            fn encode_by_ref(
                &self,
                buf: &mut <Db as sqlx::Database>::ArgumentBuffer,
            ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
                <String as sqlx::Encode<'_, Db>>::encode_by_ref(&self.to_string(), buf)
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

#[cfg(test)]
mod tests {
    #![expect(clippy::unwrap_used, reason = "ok in tests")]
    use crate::{AlwaysCase, ConversionError};
    use rstest::rstest;

    char_array_wrapper!(CharArrayTest, 3, AlwaysCase::Lower);
    char_array_wrapper!(Username, 10, AlwaysCase::Upper);

    #[test]
    fn ensure_macro_compiles() {
        char_array_wrapper!(TestCharPrivate, 5, AlwaysCase::Any);
        char_array_wrapper!(TestCharPub, 5, AlwaysCase::Any, pub);
        char_array_wrapper!(TestCharPubCrate, 5, AlwaysCase::Any, pub(crate));
    }

    #[rstest]
    #[case::empty("", ConversionError::Empty{type_name: "Username"})]
    #[case::too_long("a".repeat(11), ConversionError::MaxExceeded{max:10, actual:11, type_name: "Username"})]
    fn illegal_username(#[case] name: String, #[case] expect: ConversionError) {
        // Act
        let actual: Result<Username, ConversionError> = name.try_into();

        // Assert
        assert_eq!(actual.unwrap_err(), expect);
    }

    #[rstest]
    #[case::empty("", ConversionError::Empty{type_name: "CharArrayTest"})]
    #[case::too_long("a".repeat(5), ConversionError::MaxExceeded{max:3, actual:5, type_name: "CharArrayTest"})]
    fn illegal_char_array(#[case] value: String, #[case] expect: ConversionError) {
        // Act
        let actual: Result<CharArrayTest, ConversionError> = value.try_into();

        // Assert
        assert_eq!(actual.unwrap_err(), expect);
    }
}
