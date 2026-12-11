#[macro_export]
macro_rules! id_wrapper {
    ($name: ident, $error_name: ident $(, $v:vis)?) => {
        #[derive(Debug, thiserror::Error, PartialEq, Eq)]
        $($v)? enum $error_name {
            #[error("Negative values not supported as {name}. Value: {0}", name = stringify!($name))]
            NegativeI32(i32),
            #[error("Internal value of {name} is too large for i32. Value: {0:?}", name = stringify!($name))]
            TooBigForI32($name),
            #[error("Unable to convert str into {name}. str:{1} err_msg: {0:?}", name = stringify!($name))]
            InvalidStr(std::num::ParseIntError, String),
        }

        #[derive(
            Debug,
            serde::Serialize,
            serde::Deserialize,
            Clone,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Copy,
            Hash,
        )]
        $($v)? struct $name(u64);

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<$name> for egui::WidgetText {
            fn from(value: $name) -> Self {
                value.to_string().into()
            }
        }

        impl From<&$name> for egui::WidgetText {
            fn from(value: &$name) -> Self {
                value.to_string().into()
            }
        }

        impl From<u64> for $name {
            fn from(value: u64) -> Self {
                Self(value)
            }
        }

        impl TryFrom<i32> for $name {
            type Error = $error_name;

            fn try_from(value: i32) -> Result<Self, Self::Error> {
                if value >= 0 {
                    Ok(Self(value as u64))
                } else {
                    Err($error_name::NegativeI32(value))
                }
            }
        }

        impl From<$name> for u64 {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl TryFrom<&str> for $name {
            type Error = $error_name;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                let value: u64 = value.parse().map_err(|x| Self::Error::InvalidStr(x, value.to_string()))?;
                Ok(Self(value))
            }
        }

        impl TryFrom<$name> for i32 {
            type Error = $error_name;

            fn try_from(value: $name) -> Result<Self, Self::Error> {
                value
                    .0
                    .try_into()
                    .map_err(|_| $error_name::TooBigForI32(value))
            }
        }

        #[cfg(feature = "server_only")]
        $crate::db_types::impl_encode_for_newtype_around_u64!($name, "mysql", "postgres");

        #[cfg(feature = "server_only")]
        impl actix_web::error::ResponseError for $error_name {
            fn status_code(&self) -> actix_web::http::StatusCode {
                actix_web::http::StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    };
}

#[cfg(test)]
mod tests {

    #[test]
    fn ensure_macro_compiles() {
        id_wrapper!(TestIdPrivate, TestErrorTypePrivate);
        id_wrapper!(TestIdPub, TestErrorTypePub, pub);
        id_wrapper!(TestIdPubCrate, TestErrorTypePubCrate, pub(crate));
    }
}
